//! `me`: build Jim Hill's site into a folder.
//!
//! ```text
//! me [--out DIR] [--repo DIR] [--commit SHA] [--deployed-at TIME] [--run URL]
//!    [--preview on|off]
//! ```
//!
//! Reads `content/` and `assets/` beside `Cargo.toml`, and the product
//! projects' `docs/public.toml` and `docs/favicon.svg` under the repo root
//! (`--repo`, the folder above by default).

use std::path::PathBuf;

use me::Features;
use me::site::{self, Deploy, Paths};

fn main() -> anyhow::Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut paths = Paths {
        content: root.join("content"),
        assets: root.join("assets"),
        out: root.join("dist"),
        repo: root.parent().map_or_default(Into::into),
    };
    let mut deploy = Deploy::default();
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .ok_or_else(|| anyhow::anyhow!("{flag} needs a value"))?;
        match flag.as_str() {
            "--out" => paths.out = PathBuf::from(value),
            "--commit" => deploy.commit = value,
            "--deployed-at" => deploy.deployed_at = value,
            "--run" => deploy.run = value,
            "--preview" => deploy.features = parse_preview(&value)?,
            "--repo" => paths.repo = PathBuf::from(value),
            _ => anyhow::bail!("unknown flag {flag}"),
        }
    }
    let files = site::build(&paths, &deploy)?;
    println!("me: wrote {} files to {}", files.len(), paths.out.display());
    Ok(())
}

/// `--preview on` builds the site with every unreleased part on, to check
/// locally; `off`, the default, builds the public site.
fn parse_preview(value: &str) -> anyhow::Result<Features> {
    match value {
        "on" => Ok(Features::PREVIEW),
        "off" => Ok(Features::PUBLIC),
        _ => anyhow::bail!("--preview takes on or off, not {value}"),
    }
}
