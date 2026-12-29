//! Trunk post-build hook. Cloudflare applies wildcard headers even to a 404
//! during rollout; only grant immutable caching to files in this release.
use std::{env, fs, io::Write, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env::var_os("TRUNK_STAGING_DIR").ok_or("Run via Trunk")?);
    let path = root.join("_headers");
    fs::rename(root.join("static/_headers"), &path)?;
    let mut headers = fs::OpenOptions::new().append(true).open(path)?;
    let mut files = fs::read_dir(root.join("pkg"))?
        .map(|entry| entry.map(|e| e.file_name()))
        .collect::<Result<Vec<_>, _>>()?;
    files.sort_unstable();
    for file in &files {
        let name = file.to_str().ok_or("Non-UTF-8 asset name")?;
        let Some((stem, ext @ ("wasm" | "js" | "css"))) = name.rsplit_once('.') else {
            continue;
        };
        let Some((_, hash)) = stem.trim_end_matches("_bg").rsplit_once('-') else {
            continue;
        };
        if hash.is_empty() || !hash.bytes().all(|c| c.is_ascii_hexdigit()) {
            continue;
        }
        writeln!(headers, "\n/pkg/{name}")?;
        if ext == "wasm" {
            writeln!(headers, "  Content-Type: application/wasm")?;
        }
        writeln!(
            headers,
            "  Cache-Control: public, max-age=31536000, immutable"
        )?;
    }
    Ok(())
}
