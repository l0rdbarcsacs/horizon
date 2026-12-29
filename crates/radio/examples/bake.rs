//! Generate the shared visibility atlas without needing a previous bake.
use std::{env, error::Error, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let (Some(path), None) = (args.next(), args.next()) else {
        return Err("Usage: bake <output.bin>".into());
    };
    let path = PathBuf::from(path);
    if let Some(dir) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(dir)?;
    }
    let data = horizon_radio::model::bake();
    fs::write(&path, &data)?;
    eprintln!("Wrote {} bytes to {}", data.len(), path.display());
    Ok(())
}
