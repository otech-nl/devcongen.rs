use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::{env, io};

fn main() -> Result<(), Box<dyn Error>> {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR")?;
    let seed_dir = Path::new(&manifest_dir).join("data");
    let out_dir = env::var("OUT_DIR")?;
    let dest_path = Path::new(&out_dir).join("embedded_files.rs");

    let mut files = Vec::new();
    walk(&seed_dir, &seed_dir, &mut files)?;
    files.sort();

    let mut generated = String::from("&[\n");
    for relative_path in &files {
        let absolute_path = seed_dir.join(relative_path);
        writeln!(
            generated,
            "    EmbeddedFile {{ relative_path: {:?}, contents: include_bytes!({:?}) }},",
            relative_path.display().to_string(),
            absolute_path.display().to_string(),
        )?;
    }
    generated.push(']');

    fs::write(&dest_path, generated)?;

    println!("cargo:rerun-if-changed={}", seed_dir.display());
    Ok(())
}

/// Recursively collects file paths under `dir`, relative to `base`.
fn walk(base: &Path, dir: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            walk(base, &path, files)?;
        } else if let Ok(relative) = path.strip_prefix(base) {
            files.push(relative.to_path_buf());
            println!("cargo:rerun-if-changed={}", path.display());
        }
    }
    Ok(())
}
