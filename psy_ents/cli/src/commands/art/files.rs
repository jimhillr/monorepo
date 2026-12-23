//! Reading and writing the files the check step works with.

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use image::{ImageFormat, RgbaImage};

/// The kinds of picture the apps download.
const PICTURES: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

#[expect(
    clippy::disallowed_methods,
    reason = "reads the pipeline's TOML, JSON and SVG files"
)]
pub fn read_text(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}

#[expect(clippy::disallowed_methods, reason = "reads a picture or mask")]
pub fn read_bytes(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).with_context(|| format!("reading {}", path.display()))
}

pub fn read_picture(path: &Path) -> Result<RgbaImage> {
    Ok(image::load_from_memory(&read_bytes(path)?)
        .with_context(|| format!("decoding {}", path.display()))?
        .to_rgba8())
}

#[expect(
    clippy::disallowed_methods,
    reason = "writes a step's pictures, pages and folders"
)]
pub fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    let Some(parent) = path.parent() else {
        bail!("{} has no folder", path.display());
    };
    fs::create_dir_all(parent).with_context(|| format!("making {}", parent.display()))?;
    fs::write(path, bytes).with_context(|| format!("writing {}", path.display()))
}

pub fn write_png(path: &Path, picture: &RgbaImage) -> Result<()> {
    let mut png = Cursor::new(Vec::new());
    picture
        .write_to(&mut png, ImageFormat::Png)
        .context("encoding a PNG")?;
    write(path, &png.into_inner())
}

/// Every `try-N.<ext>` picture in an item's results folder, by number.
#[expect(clippy::disallowed_methods, reason = "lists an item's results")]
pub fn tries(dir: &Path) -> Result<Vec<(u32, PathBuf)>> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).with_context(|| format!("listing {}", dir.display()))? {
        let path = entry?.path();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_lowercase)
            .unwrap_or_default();
        let number = path
            .file_stem()
            .and_then(|s| s.to_str())
            .and_then(|s| s.strip_prefix("try-"))
            .and_then(|n| n.parse::<u32>().ok());
        if let (Some(n), true) = (number, PICTURES.contains(&ext.as_str())) {
            out.push((n, path));
        }
    }
    out.sort_by_key(|(n, _)| *n);
    Ok(out)
}
