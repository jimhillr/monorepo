//! `psy-ents art ingest`: take the pictures Jim downloaded for a batch, in
//! any order and with any names, match each to its item, keep it as the
//! item's next try beside the others, and note it in the run record.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::Args;
use image::RgbaImage;

use crate::batch::BatchFile;
use crate::commands::art::batch::{BATCH_FILE, SHEETS, together_path};
use crate::commands::art::stitch::SEAMS;
use crate::ingest::{
    Match, Matcher, Reason, book_in, by_character, by_name, same_picture, side_by_side, small,
};
use crate::key::KEY;
use crate::person_seat::{App, UPLOAD};
use crate::record::{Recorded, RunRecord};
use crate::seat::Flow;
use crate::stitch::{change, fit};

/// The kinds of picture the apps download.
const PICTURES: [&str; 4] = ["png", "jpg", "jpeg", "webp"];
/// Height of each picture on an item's side-by-side sheet.
const SHEET_HEIGHT: u32 = 360;

#[derive(Debug, Args)]
pub struct Ingest {
    /// The batch folder `psy-ents art batch` made (it holds `batch.toml`).
    #[arg(long)]
    batch: PathBuf,
    /// Where the pictures were made, if not where the batch said: Jim may
    /// run a Flow batch in the Gemini app when Flow is down.
    #[arg(long, value_enum)]
    app: Option<App>,
    /// Where run records go; the same folder the batch used.
    #[arg(long)]
    runs: PathBuf,
    /// The folder of downloaded pictures.
    downloads: PathBuf,
}

/// Say that a picture matched nothing, and what came closest.
fn say_unsure(file: &str, top: &[(usize, f64)], ids: &[String]) {
    let near = top
        .iter()
        .map(|(i, s)| format!("{} {s:.2}", ids[*i]))
        .collect::<Vec<_>>()
        .join(", ");
    println!(
        "{file}: no clear match (closest: {}); kept in results/unsure. Rename it in the downloads to hold its item id and ingest again.",
        if near.is_empty() { "none" } else { &near }
    );
}

impl Ingest {
    /// Match, keep and record every picture in the downloads folder.
    ///
    /// # Errors
    ///
    /// When the batch or a picture can't be read, or results can't be
    /// written.
    pub fn run(self) -> Result<()> {
        let batch: BatchFile = toml::from_str(&read_text(&self.batch.join(BATCH_FILE))?)
            .with_context(|| format!("reading {}", self.batch.join(BATCH_FILE).display()))?;
        let seat_name = self.app.unwrap_or(batch.app).seat_name();
        let ids: Vec<String> = batch.items.iter().map(|i| i.id.clone()).collect();
        let sent: Vec<Option<RgbaImage>> = batch
            .items
            .iter()
            .map(|i| {
                i.upload
                    .then(|| read_picture(&self.batch.join(&i.folder).join(UPLOAD)))
                    .transpose()
            })
            .collect::<Result<_>>()?;
        let mut matcher = Matcher::new(sent.clone());
        let mut run = RunRecord::open(&self.runs, &batch.book, &batch.date)?;
        let results = self.batch.join("results");
        let uploads = self.uploads(batch.flow, &sent)?;
        let (mut kept, mut unsure, mut skipped) = (0_usize, 0_usize, 0_usize);
        let (paths, many) = ours(downloaded(&self.downloads)?, &batch.book);
        for path in paths {
            let file = file_name(&path);
            let bytes = read_bytes(&path)?;
            let picture = image::load_from_memory(&bytes)
                .with_context(|| format!("decoding {}", path.display()))?
                .to_rgba8();
            if uploads.iter().any(|u| same_picture(u, &picture)) {
                // A whole project's download holds what was uploaded too.
                skipped += 1;
                continue;
            }
            let cast = batch.flow == Flow::Cast;
            let found = named(file, &ids, cast)
                .map(|i| Match::Item(i, Reason::Name))
                // Only its name can tell whose cast sheet it is, a new
                // layout, or which book a page is from.
                .or_else(|| (cast || many).then(|| Match::Unsure(Vec::new())))
                .unwrap_or_else(|| matcher.pick(&picture));
            let index = match found {
                Match::Item(i, _) => i,
                Match::Unsure(top) => {
                    unsure += 1;
                    copy(&path, &results.join("unsure").join(file))?;
                    say_unsure(file, &top, &ids);
                    continue;
                }
            };
            let id = &ids[index];
            match run.record_result(batch.flow, id, seat_name, &bytes)? {
                Recorded::Again(n) => println!("{file}: already {id} try {n}"),
                Recorded::New(n) => {
                    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("png");
                    let to = results
                        .join(id)
                        .join(format!("try-{n}.{}", ext.to_lowercase()));
                    copy(&path, &to)?;
                    kept += 1;
                    let how = match &found {
                        Match::Item(_, Reason::Layout(s)) => format!("layout {s:.2}"),
                        _ => "file name".to_owned(),
                    };
                    println!("{file}: {id} try {n} ({how})");
                    if batch.flow == Flow::Clean
                        && let Some(sent) = &sent[index]
                    {
                        self.measure(&mut run, id, n, sent, &picture)?;
                    }
                }
            }
        }
        for (i, id) in ids.iter().enumerate() {
            Self::sheet(&results.join(id), sent[i].as_ref())?;
        }
        let record = run.save(&self.runs)?;
        println!(
            "{kept} new tries kept in {}, {unsure} unsure",
            results.display()
        );
        if skipped > 0 {
            println!("{skipped} were what was uploaded, skipped");
        }
        println!("run record: {}", record.display());
        Ok(())
    }

    /// Small copies of everything Jim uploaded, to tell it from what came
    /// back. Only a whole batch goes up as one project; a good clean pass
    /// may hardly change its upload, so there nothing is taken for a copy.
    fn uploads(&self, flow: Flow, sent: &[Option<RgbaImage>]) -> Result<Vec<RgbaImage>> {
        if !matches!(flow, Flow::Whole | Flow::Cast) {
            return Ok(Vec::new());
        }
        let mut out: Vec<RgbaImage> = sent.iter().flatten().map(small).collect();
        for path in pictures(&self.batch.join(SHEETS))? {
            out.push(small(&read_picture(&path)?));
        }
        let key = together_path(&self.batch, KEY);
        if key.exists() {
            out.push(small(&read_picture(&key)?));
        }
        Ok(out)
    }

    /// For a clean try: how much it changed away from the stitched
    /// spread's seams, which it was asked to leave alone (decision 0002
    /// point 3), kept in the run record.
    fn measure(
        &self,
        run: &mut RunRecord,
        id: &str,
        n: u32,
        sent: &RgbaImage,
        picture: &RgbaImage,
    ) -> Result<()> {
        let path = self.batch.join(SEAMS).join(format!("{id}.png"));
        if !path.exists() {
            println!("{id}: no seams beside the batch, so the clean pass isn't measured");
            return Ok(());
        }
        let seams = crate::scaffold::render::read_mask(&read_bytes(&path)?)
            .with_context(|| format!("decoding {}", path.display()))?;
        let fitted = fit(picture, sent);
        let moved = change(sent, &fitted.picture, &seams);
        run.note_change(Flow::Clean, id, n, moved.outside)?;
        println!(
            "{id} try {n}: changed {:.1}% away from the seams, {:.1}% on them",
            moved.outside * 100.0,
            moved.inside * 100.0
        );
        Ok(())
    }

    /// Write `side-by-side.png` for one item: what was sent, then each try.
    fn sheet(dir: &Path, sent: Option<&RgbaImage>) -> Result<()> {
        let tries = pictures(dir)?
            .into_iter()
            .filter(|p| {
                p.file_stem()
                    .and_then(|s| s.to_str())
                    .is_some_and(|s| s.starts_with("try-"))
            })
            .map(|p| read_picture(&p))
            .collect::<Result<Vec<_>>>()?;
        if tries.is_empty() {
            return Ok(());
        }
        let all: Vec<RgbaImage> = sent.into_iter().cloned().chain(tries).collect();
        let mut png = std::io::Cursor::new(Vec::new());
        side_by_side(&all, SHEET_HEIGHT).write_to(&mut png, image::ImageFormat::Png)?;
        write(&dir.join("side-by-side.png"), &png.into_inner())
    }
}

fn file_name(path: &Path) -> &str {
    path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
}

/// The item a file name says, by its id or, for a cast sheet, its character.
fn named(file: &str, ids: &[String], cast: bool) -> Option<usize> {
    by_name(file, ids).or_else(|| cast.then(|| by_character(file, ids)).flatten())
}

/// This book's pictures, and whether the download holds several books: then
/// a name says whose it is.
fn ours(mut paths: Vec<PathBuf>, book: &str) -> (Vec<PathBuf>, bool) {
    let number = book.split('-').next().unwrap_or_default();
    let many = paths.iter().any(|p| book_in(file_name(p)).is_some());
    if many {
        let all = paths.len();
        paths.retain(|p| !not_ours(file_name(p), number));
        println!(
            "{} were another book's, a sheet or a key, skipped",
            all - paths.len()
        );
    }
    (paths, many)
}

/// In a download of several books: another book's picture, or a character
/// sheet or key that went up with them.
fn not_ours(file: &str, number: &str) -> bool {
    let name = file.to_lowercase();
    name.starts_with(KEY)
        || name.starts_with("character-")
        || book_in(file).is_some_and(|n| n != number)
}

/// Every picture in the downloads and the folders in them: Flow hands back
/// a whole project as one zip of folders.
#[expect(clippy::disallowed_methods, reason = "lists the downloads' folders")]
fn downloaded(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out = pictures(dir)?;
    if dir.is_dir() {
        let mut inner: Vec<PathBuf> = fs::read_dir(dir)
            .with_context(|| format!("listing {}", dir.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_dir() && !p.is_symlink())
            .collect();
        inner.sort();
        for folder in inner {
            out.extend(downloaded(&folder)?);
        }
    }
    Ok(out)
}

/// Every picture file directly in `dir`, by name; none if it doesn't exist.
#[expect(
    clippy::disallowed_methods,
    reason = "lists the downloads or results folder"
)]
fn pictures(dir: &Path) -> Result<Vec<PathBuf>> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out: Vec<PathBuf> = fs::read_dir(dir)
        .with_context(|| format!("listing {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| PICTURES.contains(&e.to_lowercase().as_str()))
        })
        .collect();
    out.sort();
    Ok(out)
}

fn read_picture(path: &Path) -> Result<RgbaImage> {
    Ok(image::load_from_memory(&read_bytes(path)?)
        .with_context(|| format!("decoding {}", path.display()))?
        .to_rgba8())
}

#[expect(clippy::disallowed_methods, reason = "reads batch.toml")]
fn read_text(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}

#[expect(clippy::disallowed_methods, reason = "reads a picture")]
fn read_bytes(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).with_context(|| format!("reading {}", path.display()))
}

#[expect(
    clippy::disallowed_methods,
    reason = "copies a picture into the results"
)]
fn copy(from: &Path, to: &Path) -> Result<()> {
    let Some(parent) = to.parent() else {
        bail!("{} has no folder", to.display());
    };
    fs::create_dir_all(parent).with_context(|| format!("making {}", parent.display()))?;
    fs::copy(from, to).with_context(|| format!("copying {}", from.display()))?;
    Ok(())
}

#[expect(clippy::disallowed_methods, reason = "writes a side-by-side sheet")]
fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::write(path, bytes).with_context(|| format!("writing {}", path.display()))
}
