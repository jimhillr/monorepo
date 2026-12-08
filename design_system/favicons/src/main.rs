//! `favicons`: render every project's favicon from its `docs/favicon.toml`
//! (the jimhillr favicon system, design_system/docs/favicons.md).
//!
//! ```text
//! favicons render [--root <repo>]   write docs/favicon.svg and every output each spec lists
//! favicons check  [--root <repo>]   the same, but only report files that are missing or stale
//! ```
//!
//! A project is a top-level folder with a `mise.toml`, the same as
//! `chores user-docs`. `chores favicons` checks every project has a spec;
//! this binary does the rendering, because PNG and ICO need a rasterizer.

use design_system_favicon::{Composed, Format, load};
use resvg::{tiny_skia, usvg};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::{env, fs};

/// The sizes inside every `.ico`.
const ICO_SIZES: [u32; 3] = [16, 32, 48];

fn projects(root: &Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for entry in fs::read_dir(root).map_err(|e| format!("{}: {e}", root.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with('.') && entry.path().join("mise.toml").is_file() {
            out.push(name);
        }
    }
    out.sort();
    Ok(out)
}

fn rasterize(svg: &str, size: u32) -> Result<Vec<u8>, String> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default())
        .map_err(|e| e.to_string())?;
    let mut pixmap = tiny_skia::Pixmap::new(size, size).ok_or("bad size")?;
    #[allow(clippy::cast_precision_loss)]
    let scale = size as f32 / tree.size().width();
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    pixmap.encode_png().map_err(|e| e.to_string())
}

/// A Windows icon whose images are PNGs (supported since Windows Vista and
/// by every browser).
fn ico(pngs: &[(u32, Vec<u8>)]) -> Result<Vec<u8>, String> {
    let count = u16::try_from(pngs.len()).map_err(|e| e.to_string())?;
    let mut out = vec![0, 0, 1, 0];
    out.extend(count.to_le_bytes());
    let mut offset = 6 + 16 * u32::from(count);
    for (size, png) in pngs {
        let side = u8::try_from(*size).map_err(|_| "ico sizes are under 256")?;
        let len = u32::try_from(png.len()).map_err(|e| e.to_string())?;
        out.extend([side, side, 0, 0]);
        out.extend(1u16.to_le_bytes());
        out.extend(32u16.to_le_bytes());
        out.extend(len.to_le_bytes());
        out.extend(offset.to_le_bytes());
        offset += len;
    }
    for (_, png) in pngs {
        out.extend(png);
    }
    Ok(out)
}

/// Every file one icon produces, paths from the repo root.
fn files(project: &str, c: &Composed) -> Result<Files, String> {
    let mut out = vec![(PathBuf::from(&c.svg_file), c.rounded.clone().into_bytes())];
    for o in &c.icon.output {
        let bytes = match o.format()? {
            Format::Svg => c.rounded.clone().into_bytes(),
            Format::Png(size) => rasterize(&c.square, size)?,
            Format::Ico => {
                let mut pngs = Vec::new();
                for s in ICO_SIZES {
                    pngs.push((s, rasterize(&c.rounded, s)?));
                }
                ico(&pngs)?
            }
        };
        out.push((Path::new(project).join(&o.path), bytes));
    }
    Ok(out)
}

/// Files to write: path from the repo root and contents.
type Files = Vec<(PathBuf, Vec<u8>)>;

/// Every file every project's spec produces, and the problems found.
fn plan(root: &Path) -> Result<(Files, Vec<String>), String> {
    let mut out = Vec::new();
    let mut problems = Vec::new();
    for project in projects(root)? {
        match load(root, &project) {
            Ok(icons) => {
                for c in &icons {
                    out.extend(files(&project, c)?);
                }
            }
            Err(found) => problems.extend(found),
        }
    }
    Ok((out, problems))
}

fn run() -> Result<bool, String> {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_default();
    let mut root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    while let Some(a) = args.next() {
        match a.as_str() {
            "--root" => root = PathBuf::from(args.next().ok_or("--root needs a path")?),
            other => return Err(format!("unknown argument {other:?}")),
        }
    }
    if !matches!(command.as_str(), "render" | "check") {
        return Err("usage: favicons render|check [--root <repo>]".into());
    }
    let (files, problems) = plan(&root)?;
    for p in &problems {
        eprintln!("favicons: {p}");
    }
    let mut stale = 0;
    for (path, bytes) in &files {
        let full = root.join(path);
        if fs::read(&full).ok().as_deref() == Some(bytes.as_slice()) {
            continue;
        }
        if command == "render" {
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            fs::write(&full, bytes).map_err(|e| format!("{}: {e}", full.display()))?;
            println!("favicons: wrote {}", path.display());
        } else {
            eprintln!(
                "favicons: {} is missing or stale; run `mise run favicons` in design_system",
                path.display()
            );
            stale += 1;
        }
    }
    println!(
        "favicons: {} file(s), {} problem(s){}",
        files.len(),
        problems.len(),
        if command == "check" {
            format!(", {stale} stale")
        } else {
            String::new()
        }
    );
    Ok(problems.is_empty() && stale == 0)
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("favicons: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn ico_header_points_at_each_png() {
        let out = ico(&[(16, vec![1, 2]), (32, vec![3])]).unwrap();
        assert_eq!(&out[..6], &[0, 0, 1, 0, 2, 0]);
        // First entry: 16x16, length 2, offset 6 + 32.
        assert_eq!(out[6], 16);
        assert_eq!(&out[14..18], &2u32.to_le_bytes());
        assert_eq!(&out[18..22], &38u32.to_le_bytes());
        assert_eq!(&out[34..38], &40u32.to_le_bytes());
        assert_eq!(&out[38..], &[1, 2, 3]);
    }

    #[test]
    fn rasterize_makes_a_png_of_the_size() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" fill="#123456"/></svg>"##;
        let png = rasterize(svg, 48).unwrap();
        assert_eq!(&png[1..4], b"PNG");
        // Width and height in the IHDR chunk.
        assert_eq!(&png[16..20], &48u32.to_be_bytes());
        assert_eq!(&png[20..24], &48u32.to_be_bytes());
    }
}
