//! `psy-ents-site`: build the Psy-Ents website.
//!
//! ```text
//! psy-ents-site build --deployed-at TIME [--out DIR] [--reader DIR]
//!                     [--commit SHA] [--run URL]
//! psy-ents-site pictures --bucket NAME [--out DIR]
//! psy-ents-site pack SLUG EDITION BOOKLET.pdf
//! ```
//!
//! `build` prerenders every page and lays out the books' files that are here.
//! `pictures` brings the rest, and the PDFs, from the Git LFS store when deploying.
//! `pack` cuts a finished book's booklet PDF into its page pictures.

use std::path::{Path, PathBuf};

use anyhow::Context as _;
use psy_ents_site::site::{self, Deploy, Paths};
use psy_ents_site::{books, pack};

fn main() -> anyhow::Result<()> {
    let site = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((command, rest)) if command == "build" => build(site, rest),
        Some((command, rest)) if command == "pictures" => pictures(&site, rest),
        Some((command, [slug, edition, booklet])) if command == "pack" => {
            make_pack(&site, slug, edition, Path::new(booklet))
        }
        _ => anyhow::bail!("use build, pictures or pack; see src/main.rs"),
    }
}

/// The value after `name`, if it is there.
fn flag(args: &[String], name: &str) -> Option<String> {
    let at = args.iter().position(|a| a == name)?;
    args.get(at + 1).cloned()
}

fn build(site: PathBuf, args: &[String]) -> anyhow::Result<()> {
    let paths = Paths {
        out: flag(args, "--out").map_or_else(|| site.join("dist"), PathBuf::from),
        reader: flag(args, "--reader").map_or_else(|| site.join("target/reader"), PathBuf::from),
        site,
    };
    let deploy = Deploy {
        commit: flag(args, "--commit").unwrap_or_default(),
        deployed_at: flag(args, "--deployed-at").unwrap_or_default(),
        run: flag(args, "--run").unwrap_or_default(),
    };
    let waiting = site::build(&paths, &deploy)?;
    println!(
        "psy-ents-site: wrote {}; {waiting} picture packs and PDFs still to come",
        paths.out.display()
    );
    Ok(())
}

fn pictures(site: &Path, args: &[String]) -> anyhow::Result<()> {
    let bucket = flag(args, "--bucket").context("--bucket names the LFS store's bucket")?;
    let out = flag(args, "--out").map_or_else(|| site.join("dist"), PathBuf::from);
    let fetched = site::fetch_books(site, &out, &bucket)?;
    println!("psy-ents-site: fetched {fetched} files of pictures and PDFs");
    Ok(())
}

#[expect(clippy::disallowed_methods, reason = "removes its own work folder")]
fn make_pack(site: &Path, slug: &str, edition: &str, booklet: &Path) -> anyhow::Result<()> {
    let known = books::entries(site)?
        .iter()
        .any(|e| e.slug == slug && e.editions.iter().any(|e| e == edition));
    anyhow::ensure!(known, "{slug} {edition} is not in books.toml");
    let work = std::env::temp_dir().join(format!("psy-ents-pack-{slug}-{}", std::process::id()));
    let zip = pack::path(site, edition, slug);
    pack::make(edition, booklet, &zip, &work)?;
    std::fs::remove_dir_all(&work)?;
    println!("psy-ents-site: wrote {}", zip.display());
    Ok(())
}
