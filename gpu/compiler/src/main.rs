use naga::valid::{Capabilities, ValidationFlags, Validator};
use naga::ShaderStage::{Compute, Fragment, Vertex};
use naga::{AddressSpace, ImageClass, ImageDimension, StorageAccess, StorageFormat, TypeInner};
use spirv_builder::{ModuleResult, SpirvBuilder};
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
    Validator::new(ValidationFlags::all(), Capabilities::empty())
        .validate(&module)
        .map_err(|e| e.emit_to_string(&source))?;
    let expected: &[_] = if compute {
        &[(Compute, "transfer_compute")]
    } else {
        &[
            (Vertex, "vertex"),
            (Fragment, "map"),
            (Fragment, "shade"),
            (Fragment, "accumulate"),
        ]
    };
    if module.entry_points.len() != expected.len() {
        return Err("unexpected number of WGSL entry points".into());
    }
    for &(stage, name) in expected {
        if !module
            .entry_points
            .iter()
            .any(|entry| entry.stage == stage && entry.name == name)
        {
            return Err(format!("missing WGSL {stage:?} entry point `{name}`").into());
        }
    }

    if compute {
        validate_transfer(&module)?;
    }
    Ok(source)
}

fn validate_transfer(module: &naga::Module) -> Result<(), Box<dyn Error>> {
    if module.entry_points[0].workgroup_size != [8, 8, 1] {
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
