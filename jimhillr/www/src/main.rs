//! `www`: build the public jimhillr site into a folder.
//!
//! ```text
//! www [--out DIR] [--repo DIR] [--commit SHA] [--deployed-at TIME] [--run URL]
//!     [--preview on|off]
//! ```
//!
//! Reads every product's `docs/public.toml` from the repository (two
//! folders up by default) and `assets/` beside `Cargo.toml`.

use std::path::PathBuf;

use www::Features;
use www::site::{self, Deploy, Paths};

fn main() -> anyhow::Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut paths = Paths {
        repo: root.join("../.."),
        assets: root.join("assets"),
        out: root.join("dist"),
    };
    let mut deploy = Deploy::default();
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| anyhow::anyhow!("{flag} needs a value"))?;
        match flag.as_str() {
            "--out" => paths.out = PathBuf::from(value),
            "--repo" => paths.repo = PathBuf::from(value),
            "--commit" => deploy.commit = value,
            "--deployed-at" => deploy.deployed_at = value,
            "--run" => deploy.run = value,
            "--preview" => deploy.features = parse_preview(&value)?,
            _ => anyhow::bail!("unknown flag {flag}"),
        }
    }
    let files = site::build(&paths, &deploy)?;
    println!(
        "www: wrote {} files to {}",
        files.len(),
        paths.out.display()
    );
    Ok(())
}

/// `--preview on` builds the private preview copy with every unreleased
/// part on; `off`, the default, builds the public site.
fn parse_preview(value: &str) -> anyhow::Result<Features> {
    match value {
        "on" => Ok(Features::PREVIEW),
        "off" => Ok(Features::PUBLIC),
        _ => anyhow::bail!("--preview takes on or off, not {value}"),
    }
}
