use std::cell::OnceCell;

use wgpu::{BindingResource, CommandEncoder, TextureUsages, TextureView};

use super::{target, Params, Renderer, Targets, HISTORY};

// Tied to the ray-map size. A moving camera needs just one HDR texture;
// allocate its partner only on the first stationary refinement.
#[derive(Default)]
pub(super) struct Buffers {
    history: [OnceCell<History>; 2],
    pyramid: OnceCell<Pyramid>,
}

struct History {
    view: TextureView,
    accumulate: OnceCell<wgpu::BindGroup>,
    reduce: OnceCell<wgpu::BindGroup>,
    direct: OnceCell<wgpu::BindGroup>,
    glare: OnceCell<wgpu::BindGroup>,
}

struct Pyramid {
    levels: [TextureView; 4],
    // Only the first reduction depends on which history is current.
    sources: [wgpu::BindGroup; 3],
}

impl Renderer {
    fn hdr(&self, size: (u32, u32)) -> TextureView {
        target(
            &self.device,
            size,
            HISTORY,
            TextureUsages::RENDER_ATTACHMENT,
        )
    }

    fn reduction_source(&self, source: &TextureView) -> wgpu::BindGroup {
        self.reduce.bind(
            &self.device,
            [
                self.uniform.as_entire_binding(),
                BindingResource::TextureView(source),
            ],
        )
    }

    fn pyramid(&self) -> Pyramid {
        let mut size = (self.config.width, self.config.height);
        let levels = std::array::from_fn(|_| {
            size = (size.0.div_ceil(2), size.1.div_ceil(2));
            self.hdr(size)
        });
        let sources = std::array::from_fn(|i| self.reduction_source(&levels[i]));
        Pyramid { levels, sources }
    }

    pub(super) fn render_scene(
        &self,
        encoder: &mut CommandEncoder,
        targets: &Targets,
        display: &TextureView,
        params: &Params,
        sample: usize,
        queries: Option<&wgpu::QuerySet>,
    ) {
        let history = |index: usize| {
            targets.post.history[index].get_or_init(|| History {
                view: self.hdr((self.config.width, self.config.height)),
                accumulate: OnceCell::new(),
                reduce: OnceCell::new(),
                direct: OnceCell::new(),
                glare: OnceCell::new(),
            })
        };
        let current = history(sample % 2);
        if sample == 0 {
            // Shade writes alpha = 1. A new camera/time never reads stale history.
            self.shade.as_ref().unwrap_or(&self.accumulate).run(
                encoder,
                &targets.shade_group,
                [&current.view],
                None,
            );
        } else {
            let previous = history(1 - sample % 2);
            let group = previous.accumulate.get_or_init(|| {
                self.accumulate.bind(
                    &self.device,
                    [
                        self.uniform.as_entire_binding(),
                        BindingResource::TextureView(&targets.rays[0]),
                        BindingResource::TextureView(&targets.rays[1]),
                        BindingResource::TextureView(&self.stars),
                        BindingResource::TextureView(&previous.view),
                    ],
                )
            });
            self.accumulate.run(encoder, group, [&current.view], None);
        }

        // On software, request the inexpensive resolve without downgrading
        // the ray integration or the scene-linear shading quality.
        let uniform = if let Some(buffer) = &self.software_resolve {
            let mut fast = *params;
            fast.fx.y = 0.0;
            self.queue
                .write_buffer(buffer, 0, bytemuck::bytes_of(&fast));
            buffer
        } else {
            &self.uniform
        };
        let (levels, group) = if params.fx.x <= 0.5 && params.fx.y >= 0.5 && !self.software() {
            let pyramid = targets.post.pyramid.get_or_init(|| self.pyramid());
            let first = current
                .reduce
                .get_or_init(|| self.reduction_source(&current.view));
            self.reduce.run(encoder, first, [&pyramid.levels[0]], None);
            for (source, dest) in pyramid.sources.iter().zip(&pyramid.levels[1..]) {
                self.reduce.run(encoder, source, [dest], None);
            }
            (pyramid.levels.each_ref(), &current.glare)
        } else {
            // The shader skips all four taps. Alias read-only slots to the
            // scene so these modes need neither pyramid memory nor dispatches.
            ([&current.view; 4], &current.direct)
        };
        let resolve = group.get_or_init(|| {
            self.resolve.bind(
                &self.device,
                [
                    uniform.as_entire_binding(),
                    BindingResource::TextureView(&current.view),
                    BindingResource::TextureView(levels[0]),
                    BindingResource::TextureView(levels[1]),
                    BindingResource::TextureView(levels[2]),
                    BindingResource::TextureView(levels[3]),
                ],
            )
        });
        self.resolve.run(
            encoder,
            resolve,
            [display],
            queries.map(|query_set| wgpu::RenderPassTimestampWrites {
                query_set,
                beginning_of_pass_write_index: None,
                end_of_pass_write_index: Some(1),
            }),
        );
    }
}
