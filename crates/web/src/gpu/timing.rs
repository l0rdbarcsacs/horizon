//! Sample complete ray-map → display passes without waiting on the GPU. A
//! busy query costs us a sample, never a frame. Results belong to one run.
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use web_sys::{WebGl2RenderingContext as Gl, WebGlQuery};
use wgpu::{Buffer, BufferUsages, CommandEncoder, Device, Features, QuerySet, Queue};

pub(crate) type Sink = Rc<Cell<Option<f64>>>;

const ELAPSED: u32 = 0x88bf; // EXT_disjoint_timer_query_webgl2, nanoseconds
const DISJOINT: u32 = 0x8fbb;

pub(super) enum Timer {
    Gl {
        context: Gl,
        query: WebGlQuery,
        pending: RefCell<Option<Sink>>,
    },
    Web {
        set: QuerySet,
        resolve: Buffer,
        read: Buffer,
        busy: Rc<Cell<bool>>,
    },
}

impl Timer {
    pub(super) fn new(device: &Device, gl: Option<&Gl>) -> Option<Self> {
        if let Some(context) = gl {
            context
                .get_extension("EXT_disjoint_timer_query_webgl2")
                .ok()??;
            return Some(Self::Gl {
                context: context.clone(),
                query: context.create_query()?,
                pending: RefCell::new(None),
            });
        }
        if !device.features().contains(Features::TIMESTAMP_QUERY) {
            return None;
        }
        let set = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("Flight GPU interval"),
            ty: wgpu::QueryType::Timestamp,
            count: 2,
        });
        let buffer = |usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Timestamp pair"),
                size: 16,
                usage,
                mapped_at_creation: false,
            })
        };
        Some(Self::Web {
            set,
            resolve: buffer(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC),
            read: buffer(BufferUsages::MAP_READ | BufferUsages::COPY_DST),
            busy: Rc::default(),
        })
    }

    pub(super) fn ready(&self) -> bool {
        match self {
            Self::Web { busy, .. } => !busy.get(),
            Self::Gl {
                context,
                query,
                pending,
            } => {
                if pending.borrow().is_none() {
                    return true;
                }
                if context
                    .get_query_parameter(query, Gl::QUERY_RESULT_AVAILABLE)
                    .as_bool()
                    != Some(true)
                {
                    return false;
                }
                let target = pending.take().unwrap();
                if context
                    .get_parameter(DISJOINT)
                    .ok()
                    .and_then(|v| v.as_bool())
                    == Some(false)
                {
                    if let Some(ns) = context
                        .get_query_parameter(query, Gl::QUERY_RESULT)
                        .as_f64()
                        .filter(|v| *v > 0.0 && v.is_finite())
                    {
                        target.set(Some(ns * 1e-6));
                    }
                }
                true
            }
        }
    }

    pub(super) fn timestamps(&self) -> Option<&QuerySet> {
        match self {
            Self::Web { set, .. } => Some(set),
            _ => None,
        }
    }

    pub(super) fn resolve(&self, encoder: &mut CommandEncoder) {
        match self {
            Self::Gl { context, query, .. } => context.begin_query(ELAPSED, query),
            Self::Web {
                set, resolve, read, ..
            } => {
                encoder.resolve_query_set(set, 0..2, resolve, 0);
                encoder.copy_buffer_to_buffer(resolve, 0, read, 0, 16);
            }
        }
    }

    pub(super) fn collect(&self, queue: &Queue, sink: &Sink) {
        match self {
            Self::Gl {
                context, pending, ..
            } => {
                context.end_query(ELAPSED);
                pending.replace(Some(sink.clone()));
            }
            Self::Web { read, busy, .. } => {
                busy.set(true);
                let (target, buffer, pending) = (sink.clone(), read.clone(), busy.clone());
                let ms = f64::from(queue.get_timestamp_period()) * 1e-6;
                read.slice(..)
                    .map_async(wgpu::MapMode::Read, move |status| {
                        if status.is_ok() {
                            let bytes = buffer.slice(..).get_mapped_range();
                            let start = u64::from_le_bytes(bytes[..8].try_into().unwrap());
                            let end = u64::from_le_bytes(bytes[8..].try_into().unwrap());
                            drop(bytes);
                            buffer.unmap();
                            if end > start {
                                target.set(Some((end - start) as f64 * ms));
                            }
                        }
                        pending.set(false);
                    });
            }
        }
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        if let Self::Gl { context, query, .. } = self {
            context.delete_query(Some(query));
        }
    }
}
