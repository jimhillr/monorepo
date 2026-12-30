//! An edition's page pictures travel as one zip, `books/<edition>/<slug>.zip`,
//! kept in Git LFS (`psy_ents` decision 0003). [`make`] cuts the pages out of a booklet
//! PDF; [`fetch`] brings a pack from the LFS store at deploy time and
//! [`open`] lays its pictures out in the site.

use std::fs;
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process;

use anyhow::Context as _;
use sha2::{Digest as _, Sha256};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

/// A book's story openings.
pub const SPREADS: usize = 12;
/// A book's pages, covers and end pages included.
pub const PAGES: usize = 28;
/// A page picture's side, in pixels: a phone's whole width at its own
/// sharpness, and about what the paintings hold.
pub const SIDE: u32 = 1080;
/// The small cover's side, in pixels.
pub const COVER_SIDE: usize = 360;

/// The booklet's sheet, in hundredths of an inch: two square pages side by
/// side (`v3/tools/draw/build4.js` and `cli/src/bind/sheets.rs`).
const PAGE: f64 = 525.0;
const LEFT: f64 = 25.0;
const TOP: f64 = 150.0;
/// Version 1's sheets hold their pages in the middle, a little lower.
const TOP_V1: f64 = 162.5;

/// How far down the sheet an edition's pages start.
fn top(edition: &str) -> f64 {
    if edition == "v1" { TOP_V1 } else { TOP }
}

/// Where the pack of one edition of a book is kept.
#[must_use]
pub fn path(site: &Path, edition: &str, slug: &str) -> PathBuf {
    site.join("books").join(edition).join(format!("{slug}.zip"))
}

/// The files a pack holds.
#[must_use]
pub fn names() -> Vec<String> {
    let pages = (1..=PAGES).map(|p| format!("{p:02}.webp"));
    std::iter::once("cover.webp".to_string())
        .chain(pages)
        .collect()
}

/// The SHA-256 and size a Git LFS pointer names, or none for a real file.
#[must_use]
pub fn pointer(bytes: &[u8]) -> Option<(String, u64)> {
    let text = std::str::from_utf8(bytes.get(..bytes.len().min(400))?).ok()?;
    if !text.starts_with("version https://git-lfs.github.com/spec/v1") {
        return None;
    }
    let field = |name: &str| text.lines().find_map(|l| l.strip_prefix(name));
    let oid = field("oid sha256:")?.to_string();
    let plain = oid.len() == 64 && oid.bytes().all(|b| b.is_ascii_hexdigit());
    plain.then_some((oid, field("size ")?.parse().ok()?))
}

fn sha256(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut out, b| {
            let _ = write!(out, "{b:02x}");
            out
        })
}

/// A pack's SHA-256, whether it is here or only its LFS pointer is.
///
/// # Errors
/// When there is no pack.
pub fn digest(pack: &Path) -> anyhow::Result<String> {
    Ok(identity(pack)?.0)
}

/// The SHA-256 and size of a Git LFS file, whether it is here or only its
/// pointer is.
///
/// # Errors
/// When there is no such file.
#[expect(clippy::disallowed_methods, reason = "reads the file or its pointer")]
pub fn identity(file: &Path) -> anyhow::Result<(String, u64)> {
    let bytes = fs::read(file).with_context(|| file.display().to_string())?;
    Ok(pointer(&bytes).unwrap_or_else(|| (sha256(&bytes), bytes.len() as u64)))
}

/// Which side of which sheet holds `page` (from 1), and whether it is the
/// left half. The booklet is printed to fold and staple, so the pages of one
/// side are not neighbors.
#[must_use]
pub fn place(page: usize) -> (usize, bool) {
    let sheet = |i: usize, back: bool| 2 * i + usize::from(back) + 1;
    if page <= PAGES / 2 {
        // 1 is right of sheet 1's front, 2 left of its back, 3 right of
        // sheet 2's front.
        let back = page.is_multiple_of(2);
        (sheet((page - 1) / 2, back), back)
    } else {
        let from_end = PAGES - page;
        let back = from_end % 2 == 1;
        (sheet(from_end / 2, back), !back)
    }
}

#[expect(clippy::disallowed_types, reason = "runs the tool it is given")]
fn run(command: &mut process::Command) -> anyhow::Result<()> {
    let name = command.get_program().to_string_lossy().into_owned();
    let status = command
        .status()
        .with_context(|| format!("{name} is not installed"))?;
    anyhow::ensure!(status.success(), "{name} failed: {status}");
    Ok(())
}

/// Cut a booklet PDF into page pictures and write them to `pack`. Needs
/// `pdftoppm` (poppler) and `convert` (`ImageMagick`), as the art pipeline
/// does.
///
/// # Errors
/// When the PDF isn't a 28-page booklet, or a tool is missing or fails.
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "runs pdftoppm and convert in a work folder"
)]
pub fn make(edition: &str, booklet: &Path, pack: &Path, work: &Path) -> anyhow::Result<()> {
    fs::create_dir_all(work)?;
    if let Some(folder) = pack.parent() {
        fs::create_dir_all(folder)?;
    }
    let scale = f64::from(SIDE) / PAGE;
    run(process::Command::new("pdftoppm")
        .args(["-png", "-r", &format!("{:.4}", scale * 100.0)])
        .arg(booklet)
        .arg(work.join("side")))?;
    let sides = fs::read_dir(work)?.count();
    anyhow::ensure!(
        sides == PAGES / 2,
        "{} has {sides} sides, not {}",
        booklet.display(),
        PAGES / 2
    );
    std::thread::scope(|threads| {
        let jobs: Vec<_> = (0..4)
            .map(|lane| {
                threads.spawn(move || {
                    (1..=PAGES)
                        .skip(lane)
                        .step_by(4)
                        .try_for_each(|page| cut(page, top(edition), scale, work))
                })
            })
            .collect();
        jobs.into_iter().try_for_each(|job| {
            job.join()
                .map_err(|_| anyhow::anyhow!("a page did not finish"))?
        })
    })?;
    run(process::Command::new("convert")
        .arg(work.join("01.webp.png"))
        .args(["-resize", &format!("{COVER_SIDE}x{COVER_SIDE}")])
        .arg(work.join("cover.webp")))?;
    write(work, pack)
}

#[expect(clippy::disallowed_types, reason = "runs convert on one page")]
fn cut(page: usize, top: f64, scale: f64, work: &Path) -> anyhow::Result<()> {
    let (side, left) = place(page);
    let x = (if left { LEFT } else { LEFT + PAGE } * scale).round();
    let y = (top * scale).round();
    let kept = work.join(format!("{page:02}.webp.png"));
    run(process::Command::new("convert")
        .arg(work.join(format!("side-{side:02}.png")))
        .args(["-crop", &format!("{SIDE}x{SIDE}+{x}+{y}"), "+repage"])
        .arg(&kept))?;
    run(process::Command::new("convert")
        .arg(&kept)
        .arg(work.join(format!("{page:02}.webp"))))
}

/// Zip the pictures in `from`, stored as they are and with fixed dates, so
/// the same pictures always make the same pack.
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "writes the pack"
)]
fn write(from: &Path, pack: &Path) -> anyhow::Result<()> {
    let mut zip = ZipWriter::new(fs::File::create(pack)?);
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .last_modified_time(DateTime::default());
    for name in names() {
        zip.start_file(&name, options)?;
        zip.write_all(&fs::read(from.join(&name))?)?;
    }
    zip.finish()?;
    Ok(())
}

/// Lay a pack's pictures out in `folder`. Only the names a pack should hold
/// are written, so nothing in a zip can land anywhere else.
///
/// # Errors
/// When a picture is missing or isn't WebP.
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "reads the pack and writes its pictures"
)]
pub fn open(pack: &Path, folder: &Path) -> anyhow::Result<()> {
    let mut zip = ZipArchive::new(fs::File::open(pack)?)
        .with_context(|| format!("{} is not a pack", pack.display()))?;
    fs::create_dir_all(folder)?;
    for name in names() {
        let mut bytes = Vec::new();
        zip.by_name(&name)
            .with_context(|| format!("{} has no {name}", pack.display()))?
            .read_to_end(&mut bytes)?;
        anyhow::ensure!(
            bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP".as_slice()),
            "{name} in {} is not WebP",
            pack.display()
        );
        fs::write(folder.join(&name), bytes)?;
    }
    Ok(())
}

/// Bring the Git LFS file `pack` from the store's R2 bucket into `into` and check it is
/// the one the pointer names. `wrangler` reads the deploy's own token.
///
/// # Errors
/// When the store has no such object, or it doesn't match its name.
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "runs wrangler to read the LFS store's bucket"
)]
pub fn fetch(bucket: &str, pack: &Path, into: &Path) -> anyhow::Result<()> {
    let (oid, size) = pointer(&fs::read(pack)?)
        .with_context(|| format!("{} is not an LFS pointer", pack.display()))?;
    // The store's key layout (forge/lfs/src/oid.rs).
    let key = format!("{}/{}/{oid}", &oid[..2], &oid[2..4]);
    run(process::Command::new("wrangler")
        .args([
            "r2",
            "object",
            "get",
            &format!("{bucket}/{key}"),
            "--remote",
        ])
        .arg("--file")
        .arg(into))?;
    let bytes = fs::read(into)?;
    anyhow::ensure!(
        bytes.len() as u64 == size && sha256(&bytes) == oid,
        "{} came back different from its pointer",
        pack.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_has_its_own_place_on_the_sheets() {
        // From build4.js: side fronts are [28-2i, 2i+1], backs [2i+2, 27-2i].
        for i in 0..7 {
            assert_eq!(place(28 - 2 * i), (2 * i + 1, true));
            assert_eq!(place(2 * i + 1), (2 * i + 1, false));
            assert_eq!(place(2 * i + 2), (2 * i + 2, true));
            assert_eq!(place(27 - 2 * i), (2 * i + 2, false));
        }
    }

    #[test]
    fn a_pointer_is_told_from_a_pack() {
        let oid = "a".repeat(64);
        let text =
            format!("version https://git-lfs.github.com/spec/v1\noid sha256:{oid}\nsize 12\n");
        assert_eq!(pointer(text.as_bytes()), Some((oid, 12)));
        assert_eq!(pointer(b"PK\x03\x04"), None);
        let bad = "version https://git-lfs.github.com/spec/v1\noid sha256:../x\nsize 12\n";
        assert_eq!(pointer(bad.as_bytes()), None);
    }
}
