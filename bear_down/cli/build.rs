//! Hashes the simulator's source, the `bear_down/core` crate, into
//! `BEAR_DOWN_CORE_SOURCE` for the inputs key (`src/inputs.rs`, decision
//! 0019 point 1). It hashes the files themselves rather than asking git, so
//! a CI run, a local build and a build from a source archive give the same
//! key for the same code.
//!
//! The hash covers `core/Cargo.toml` and every file under `core/src`, in
//! path order, with line endings made `\n` so a Windows checkout agrees.
//! `core/fixtures` is left out: it is test data the simulator never reads.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha384};

fn main() -> std::io::Result<()> {
    let core = Path::new(env!("CARGO_MANIFEST_DIR")).join("../core");
    let manifest = core.join("Cargo.toml");
    let source = core.join("src");
    println!("cargo:rerun-if-changed={}", manifest.display());
    println!("cargo:rerun-if-changed={}", source.display());

    let mut files = vec![manifest];
    collect(&source, &mut files)?;
    files.sort();
    let mut hasher = Sha384::new();
    for file in &files {
        let name = file.strip_prefix(&core).unwrap_or(file);
        let text = std::fs::read(file)?;
        let text: Vec<u8> = text
            .iter()
            .enumerate()
            .filter(|&(index, &byte)| !(byte == b'\r' && text.get(index + 1) == Some(&b'\n')))
            .map(|(_, &byte)| byte)
            .collect();
        // The name and length first, so moving bytes between files changes
        // the hash.
        hasher.update(name.to_string_lossy().replace('\\', "/").as_bytes());
        hasher.update([0]);
        hasher.update((text.len() as u64).to_le_bytes());
        hasher.update(&text);
    }
    let hex = hasher
        .finalize()
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        });
    println!("cargo:rustc-env=BEAR_DOWN_CORE_SOURCE={hex}");
    Ok(())
}

/// Every file under `dir`, recursively.
fn collect(dir: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, files)?;
        } else {
            files.push(path);
        }
    }
    Ok(())
}
