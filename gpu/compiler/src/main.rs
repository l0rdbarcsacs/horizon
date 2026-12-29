use naga::valid::{Capabilities, FunctionInfo, ValidationFlags, Validator};
use naga::ShaderStage::{Compute, Fragment, Vertex};
use naga::{
    AddressSpace, Binding, ImageClass, ImageDimension, ScalarKind, StorageAccess, StorageFormat,
    TypeInner, VectorSize,
};
use spirv_builder::{Capability, ModuleResult, SpirvBuilder};
use std::{error::Error, fs, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    let compiler = Path::new(env!("CARGO_MANIFEST_DIR"));
    let render = build(compiler, false)?;
    let transfer = build(compiler, true)?;
    let output = compiler.join("../../crates/web/src");
    fs::write(output.join("horizon.wgsl"), render)?;
    fs::write(output.join("transfer.wgsl"), transfer)?;
    Ok(())
}

fn build(compiler: &Path, compute: bool) -> Result<String, Box<dyn Error>> {
    let mut builder = SpirvBuilder::new(compiler.join("../shader"), "spirv-unknown-naga-wgsl");
    // The nested cargo invocation otherwise inherits the app's stable toolchain file.
    builder.toolchain_overwrite = Some("nightly-2026-08-15".into());
    if compute {
        builder
            .shader_crate_features
            .features
            .push("compute".into());
        builder.target_dir_path = Some("spirv-compute".into());
    } else {
        builder = builder.capability(Capability::ImageQuery);
    }
    let ModuleResult::SingleModule(path) = builder.build()?.module else {
        return Err("HORIZON requires a single WGSL module".into());
    };
    let mut source = fs::read_to_string(path)?;
    // Rust-GPU 0.11 has no NonReadable image qualifier. Narrow the compute
    // outputs to WebGPU's write-only access before validating all uses.
    if compute && source.contains("read_write>") {
        source = source.replace("read_write>", "write>");
    }

    // Rust-GPU's writer is newer than the WGSL reader in the browser's wgpu 26.
    // Validate with that reader and no optional features before publishing.
    let module = naga::front::wgsl::parse_str(&source).map_err(|e| e.emit_to_string(&source))?;
    let info = Validator::new(ValidationFlags::all(), Capabilities::empty())
        .validate(&module)
        .map_err(|e| e.emit_to_string(&source))?;
    let expected: &[_] = if compute {
        &[
            (Compute, "transfer_compute"),
            (Compute, "transfer_software"),
        ]
    } else {
        &[
            (Vertex, "vertex"),
            (Fragment, "map"),
            (Fragment, "map_software"),
            (Fragment, "shade"),
            (Fragment, "accumulate"),
            (Fragment, "reduce"),
            (Fragment, "resolve"),
        ]
    };
    if module.entry_points.len() != expected.len() {
        return Err("unexpected number of WGSL entry points".into());
    }
    for &(stage, name) in expected {
        let Some((index, entry)) = module
            .entry_points
            .iter()
            .enumerate()
            .find(|(_, entry)| entry.stage == stage && entry.name == name)
        else {
            return Err(format!("missing WGSL {stage:?} entry point `{name}`").into());
        };
        if stage == Fragment {
            validate_fragment(&module, entry, info.get_entry_point(index))?;
        }
    }

    if compute {
        validate_transfer(&module)?;
    }
    Ok(source)
}

fn validate_fragment(
    module: &naga::Module,
    entry: &naga::EntryPoint,
    usage: &FunctionInfo,
) -> Result<(), Box<dyn Error>> {
    let name = entry.name.as_str();
    let expected = match name {
        "map" | "map_software" => 0..=0,
        "shade" => 0..=3,
        "accumulate" => 0..=4,
        "reduce" => 1..=1,
        "resolve" => 0..=5,
        _ => return Err(format!("unexpected fragment entry `{name}`").into()),
    };
    // Bindings are shared across the module, but each pipeline has its own
    // layout. Check resources actually used by this entry and its callees.
    let mut count = 0;
    for (handle, var) in module.global_variables.iter() {
        let Some(resource) = &var.binding else {
            continue;
        };
        if usage[handle].is_empty() {
            continue;
        }
        let binding = resource.binding;
        if resource.group != 0 || !expected.contains(&binding) {
            return Err(format!("unexpected `{name}` resource {resource:?}").into());
        }
        if binding == 0 {
            if var.space != AddressSpace::Uniform {
                return Err(format!("`{name}` binding 0 must be a uniform").into());
            }
        } else if !matches!(
            module.types[var.ty].inner,
            TypeInner::Image {
                dim: ImageDimension::D2,
                arrayed: false,
                class: ImageClass::Sampled {
                    kind: ScalarKind::Float,
                    multi: false
                },
            }
        ) {
            return Err(format!("`{name}` binding {binding} must be texture_2d<f32>").into());
        }
        count += 1;
    }
    if count != expected.count() {
        return Err(format!("missing resource for `{name}`").into());
    }

    // Only the transfer map writes multiple color attachments.
    if !matches!(name, "map" | "map_software")
        && !entry.function.result.as_ref().is_some_and(|out| {
            matches!(out.binding, Some(Binding::Location { location: 0, .. }))
                && matches!(
                    module.types[out.ty].inner,
                    TypeInner::Vector {
                        size: VectorSize::Quad,
                        scalar: naga::Scalar {
                            kind: ScalarKind::Float,
                            width: 4
                        }
                    }
                )
        })
    {
        return Err(format!("`{name}` must output one vec4<f32> at location 0").into());
    }
    Ok(())
}

fn validate_transfer(module: &naga::Module) -> Result<(), Box<dyn Error>> {
    if module
        .entry_points
        .iter()
        .any(|entry| entry.workgroup_size != [8, 8, 1])
    {
        return Err("transfer_compute must use 8x8x1 workgroups".into());
    }
    for binding in 0..=2 {
        let resource = naga::ResourceBinding { group: 0, binding };
        let Some((_, var)) = module
            .global_variables
            .iter()
            .find(|(_, var)| var.binding.as_ref() == Some(&resource))
        else {
            return Err(format!("missing transfer binding {binding}").into());
        };
        if binding == 0 {
            if var.space != AddressSpace::Uniform {
                return Err("transfer binding 0 must be a uniform".into());
            }
        } else if !matches!(
            module.types[var.ty].inner,
            TypeInner::Image {
                dim: ImageDimension::D2,
                arrayed: false,
                class: ImageClass::Storage {
                    format: StorageFormat::Rgba32Float,
                    access,
                },
            } if access == StorageAccess::STORE
        ) {
            return Err(
                format!("transfer binding {binding} must be write-only rgba32float").into(),
            );
        }
    }
    Ok(())
}
