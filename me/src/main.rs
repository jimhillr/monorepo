//! `me`: build Jim Hill's site into a folder.
//!
//! ```text
//! me [--out DIR] [--commit SHA] [--deployed-at TIME] [--run URL]
//! ```
//!
//! Reads `content/` and `assets/` beside `Cargo.toml`.

use std::path::PathBuf;

use me::site::{self, Deploy, Paths};

fn main() -> anyhow::Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut paths = Paths {
        content: root.join("content"),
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
            "--commit" => deploy.commit = value,
            "--deployed-at" => deploy.deployed_at = value,
            "--run" => deploy.run = value,
            _ => anyhow::bail!("unknown flag {flag}"),
        }
    }
    let files = site::build(&paths, &deploy)?;
    println!("me: wrote {} files to {}", files.len(), paths.out.display());
    Ok(())
}
