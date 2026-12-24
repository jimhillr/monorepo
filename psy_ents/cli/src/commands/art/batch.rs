//! `psy-ents art batch`: turn a book's scaffolds (and, for later passes,
//! approved cast sheets or stitched pictures) into a numbered folder per
//! item and one page for Jim to follow, and note each item in the run
//! record as handed to him.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use clap::Args;
use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, GrayImage, ImageFormat, RgbaImage};

use crate::batch::{
    Ask, BatchFile, BatchItem, INSET, Part, cast_id, described, dir_name, keeps, masked, prompt,
    prompt_for_all, sheet_name, title_name,
};
use crate::batch_page::{page, reference_key};
use crate::bind::pictures::{Sitting, sitting};
use crate::cast_sheet::together;
use crate::commands::art::stitch::{SEAMS, STITCH_FILE, StitchFile};
use crate::key::{KEY, key};
use crate::person_seat::{App, PROMPT, PersonSeat, UPLOAD, folder_name, reference_name};
use crate::pose::pose;
use crate::record::RunRecord;
use crate::scaffold::book::{self, Rect};
use crate::scaffold::page::Page;
use crate::scaffold::render::Renderer;
use crate::scaffold::{Manifest, PageEntry};
use crate::seat::{Flow, ImageSeat, Item};

/// The batch's own record inside its folder.
pub const BATCH_FILE: &str = "batch.toml";
/// The page Jim follows inside the batch folder.
pub const PAGE: &str = "batch.html";
/// Everyone's sheets together, inside the batch folder.
pub const SHEETS: &str = "sheets";
/// Every picture the one prompt calls for, under the names it uses: Jim
/// uploads this folder's pictures in one go.
pub const TOGETHER: &str = "upload";
/// The one prompt for the whole batch, beside that folder.
pub const PROMPT_FOR_ALL: &str = "prompt-for-all.txt";
/// What Jim uploads is JPEG at full size: the same picture to the eye, and
/// a whole book in one download.
const UPLOAD_QUALITY: u8 = 96;
/// The page's copies of the pictures are JPEG, so a whole book stays small
/// enough to open: 14 spreads are over 100 MB as PNG.
const PAGE_QUALITY: u8 = 92;
/// No words to keep a character clear of: a cast sheet has none.
const NOWHERE: Rect = Rect {
    x: 0.0,
    y: 0.0,
    w: 0.0,
    h: 0.0,
};

#[derive(Debug, Args)]
pub struct Batch {
    /// Which pass: cast sheets, the whole spread, the Pieces passes, or the
    /// cleanup of stitched pictures.
    #[arg(long, value_enum)]
    flow: Flow,
    /// The book's scaffold folder, the one holding `scaffold.toml`
    /// (`target/psy-ents/scaffolds/01-go-climbing`).
    #[arg(long)]
    scaffolds: PathBuf,
    /// The run's date, `YYYY-MM-DD`.
    #[arg(long)]
    date: String,
    /// Only these: a spread's number, `front` or `back`; everything
    /// scaffolded when left out. Not used by the cast flow.
    #[arg(long, value_delimiter = ',')]
    pages: Vec<Page>,
    /// Only these characters, for the cast flow: `maple,dad`. Everyone in
    /// the book who has no sheet yet when left out.
    #[arg(long, value_delimiter = ',')]
    who: Vec<String>,
    /// The manuscript data, `books.json`: the book's title and, for the
    /// cast flow, who is in it and what each character is like.
    #[arg(long)]
    books: Option<PathBuf>,
    /// Approved cast sheets, one `<character>.png` each (`miss-willow.png`),
    /// or in a folder named after the book for its own people
    /// (`05-go-storm-chasing/dad.png`, which goes first),
    /// attached to every item that character is in. The cast flow asks only
    /// for characters with no sheet there yet.
    #[arg(long)]
    cast: Option<PathBuf>,
    /// Something to say on a character's own sheet and on every page they
    /// are on, or on one page: `ben=Ben's helmet has no brim.` or
    /// `spread-07=Sam swims on his front.` Can be repeated.
    #[arg(long, value_parser = note)]
    note: Vec<(String, String)>,
    /// Which page's drawing a character's sheet starts from, for the cast
    /// flow: `lin=spread-02`. Can be repeated. Where they show largest and
    /// whole when left out, which can be behind something they hold.
    #[arg(long, value_parser = pose_on)]
    pose: Vec<(String, Page)>,
    /// For the clean flow: the stitched pictures, `spread-NN.png` and `cover-front.png`.
    #[arg(long)]
    from: Option<PathBuf>,
    /// Where Jim runs it: Flow, or the Gemini app as the fallback.
    #[arg(long, value_enum, default_value_t = App::Flow)]
    app: App,
    /// Where batches go; a folder `<date>-<book>-<flow>` is made inside.
    /// Kept out of git: Jim fetches it from the project's shared files.
    #[arg(long, default_value = "target/psy-ents/batches")]
    out: PathBuf,
    /// Where run records go. Real runs are committed under
    /// `psy_ents/v4/runs` (decision 0002 point 7).
    #[arg(long)]
    runs: PathBuf,
}

/// `<character or page>=<sentence>`, named as in layers and items.
fn note(arg: &str) -> Result<(String, String), String> {
    arg.split_once('=')
        .map(|(who, say)| (book::slug(who), say.trim().to_owned()))
        .ok_or_else(|| "expected <character or page>=<sentence>".to_owned())
}

/// `<character>=<page>`, the page as in item ids (`spread-02`).
fn pose_on(arg: &str) -> Result<(String, Page), String> {
    let (who, page) = arg
        .split_once('=')
        .ok_or_else(|| "expected <character>=<page>".to_owned())?;
    let page = page.parse().map_err(|e| format!("{e}"))?;
    Ok((book::slug(who), page))
}

/// One item before it is handed off.
pub struct Planned {
    pub id: String,
    pub picture: Option<RgbaImage>,
    pub references: Vec<PathBuf>,
    pub prompt: String,
    /// Whether the picture has the eggs on it.
    pub eggs: bool,
    /// Its part of the one prompt for the whole batch. Its characters'
    /// sheets are the references, one each.
    pub part: Option<Part>,
}

/// One of the pictures Jim uploads in one go.
pub fn together_path(dir: &Path, name: &str) -> PathBuf {
    dir.join(TOGETHER).join(format!("{name}.jpg"))
}

/// Where a batch keeps one character's sheet by itself.
pub fn sheet_path(dir: &Path, who: &str) -> PathBuf {
    dir.join(SHEETS).join(format!("{who}.png"))
}

/// The sheets of everyone on a page as one picture in the batch folder,
/// named after them; a single picture stays as it is.
fn gathered(dir: &Path, references: Vec<PathBuf>) -> Result<Vec<PathBuf>> {
    if references.len() < 2 {
        return Ok(references);
    }
    let names: Vec<&str> = references
        .iter()
        .filter_map(|r| r.file_stem()?.to_str())
        .collect();
    let path = dir.join(SHEETS).join(format!("{}.png", names.join("-")));
    if !path.exists() {
        let sheets = references
            .iter()
            .map(|r| read_png(r))
            .collect::<Result<Vec<_>>>()?;
        write(&path, &encode(&together(&sheets))?)?;
    }
    Ok(vec![path])
}

/// Hand every planned item to the person seat in the batch folder `dir`,
/// note each in the run record, and write the batch's record and page.
/// `batch` comes in with no items and goes out with them.
///
/// # Errors
///
/// When a reference can't be read or a file can't be written.
pub fn hand_off(
    dir: &Path,
    batch: &mut BatchFile,
    planned: Vec<Planned>,
    run: &mut RunRecord,
) -> Result<()> {
    let mut seat = PersonSeat::new(batch.app, dir.to_owned());
    let mut shown = BTreeMap::new();
    let mut named = BTreeMap::new();
    for (i, mut plan) in planned.into_iter().enumerate() {
        if plan.part.is_some() {
            // Each sheet by itself as well, for the one prompt and for a
            // later round.
            for r in &plan.references {
                let who = r.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
                let path = sheet_path(dir, who);
                if !path.exists() {
                    let sheet = read_png(r)?;
                    write(&path, &encode(&sheet)?)?;
                    let name = sheet_name(who);
                    write(&together_path(dir, &name), &jpeg(&sheet)?)?;
                    named.insert(name, sheet);
                }
            }
        }
        plan.references = gathered(dir, plan.references)?;
        let folder = seat.next_folder(&plan.id);
        let picture = match &plan.picture {
            Some(p) => {
                let path = folder.join(UPLOAD);
                write(&path, &encode(p)?)?;
                shown.insert(plan.id.clone(), inline(p)?);
                if plan.part.is_some() {
                    write(&together_path(dir, &plan.id), &jpeg(p)?)?;
                    named.insert(plan.id.clone(), p.clone());
                }
                Some(path)
            }
            None => None,
        };
        let item = Item {
            id: plan.id.clone(),
            flow: batch.flow,
            prompt: plan.prompt.clone(),
            picture,
            references: plan.references.clone(),
            shape: batch.shape,
        };
        for (k, r) in plan.references.iter().enumerate() {
            let key = reference_key(&reference_name(k, r));
            if let Entry::Vacant(place) = shown.entry(key) {
                place.insert(inline(&read_png(r)?)?);
            }
        }
        let reply = seat.paint(&item)?;
        run.record_try(&item, seat.name(), &reply)?;
        batch.items.push(BatchItem {
            order: i + 1,
            id: plan.id,
            folder: folder_name(i + 1, &item.id),
            upload: item.picture.is_some(),
            references: plan
                .references
                .iter()
                .enumerate()
                .map(|(k, r)| reference_name(k, r))
                .collect(),
            prompt: plan.prompt,
            eggs: plan.eggs,
            part: plan.part,
        });
    }
    if let Some(all) = prompt_for_all(&batch.items, 1) {
        write(&dir.join(PROMPT_FOR_ALL), all.as_bytes())?;
        let named: Vec<_> = named.into_iter().collect();
        let picture = key(&named, &Renderer::new(None))?;
        write(&together_path(dir, KEY), &jpeg(&picture)?)?;
    }
    write(&dir.join(BATCH_FILE), toml::to_string(batch)?.as_bytes())?;
    write(&dir.join(PAGE), page(batch, &shown)?.as_bytes())
}

impl Batch {
    /// Write the batch folder, its page and record, and note every item in
    /// the run record.
    ///
    /// # Errors
    ///
    /// When an input is missing or unreadable, the batch folder already
    /// exists, or a file can't be written.
    pub fn run(self) -> Result<()> {
        let manifest: Manifest = toml::from_str(&read_text(&self.scaffolds.join("scaffold.toml"))?)
            .context("reading scaffold.toml")?;
        let found = self.book(&manifest)?;
        let title = found
            .as_ref()
            .map_or_else(|| manifest.book.clone(), |b| b.title.clone());
        let dir = self
            .out
            .join(dir_name(&self.date, &manifest.book, self.flow, 1));
        if dir.join(BATCH_FILE).exists() {
            bail!(
                "{} already holds a batch; ingest it (`psy-ents art check --next` makes the next round), or pick another date",
                dir.display()
            );
        }
        let planned = if self.flow == Flow::Cast {
            let Some(book) = &found else {
                bail!("the cast flow needs --books for who is in the book");
            };
            self.plan_cast(&manifest, book)?
        } else {
            self.plan_pages(&manifest)?
        };
        if planned.is_empty() {
            bail!("nothing to paint in the {} flow for these pages", self.flow);
        }

        let mut run = RunRecord::open(&self.runs, &manifest.book, &self.date)?;
        let mut batch = BatchFile {
            book: manifest.book.clone(),
            title,
            date: self.date.clone(),
            flow: self.flow,
            app: self.app,
            shape: manifest.shape,
            round: 1,
            items: Vec::new(),
        };
        hand_off(&dir, &mut batch, planned, &mut run)?;
        if let (Flow::Clean, Some(from)) = (self.flow, &self.from) {
            Self::copy_seams(from, &dir, &batch)?;
        }
        let record = run.save(&self.runs)?;
        println!(
            "{} items in {} (each folder has {UPLOAD}, references and {PROMPT})",
            batch.items.len(),
            dir.display()
        );
        println!("page: {}", dir.join(PAGE).display());
        if dir.join(PROMPT_FOR_ALL).exists() {
            println!(
                "all at once: zip {} for Jim, with the words in {}",
                dir.join(TOGETHER).display(),
                dir.join(PROMPT_FOR_ALL).display()
            );
        }
        println!("run record: {}", record.display());
        Ok(())
    }

    /// Keep each stitched spread's seams beside the clean batch, outside
    /// the item folders so they are never uploaded, for ingest to measure
    /// how much the clean pass changed away from them.
    fn copy_seams(from: &Path, dir: &Path, batch: &BatchFile) -> Result<()> {
        for item in &batch.items {
            let name = format!("{}.png", item.id);
            let seams = from.join(SEAMS).join(&name);
            if seams.exists() {
                write(&dir.join(SEAMS).join(&name), &read_bytes(&seams)?)?;
            } else {
                println!(
                    "{}: no seams in {}, so ingest can't measure the clean pass",
                    item.id,
                    from.join(SEAMS).display()
                );
            }
        }
        Ok(())
    }

    fn book(&self, manifest: &Manifest) -> Result<Option<book::Book>> {
        let Some(path) = &self.books else {
            return Ok(None);
        };
        let books = book::parse_books(&read_text(path)?)?;
        Ok(Some(book::find(&books, &manifest.book)?.clone()))
    }

    fn pages<'a>(&self, manifest: &'a Manifest) -> Result<Vec<&'a PageEntry>> {
        if self.pages.is_empty() {
            return Ok(manifest.pages.iter().collect());
        }
        self.pages
            .iter()
            .map(|page| {
                manifest
                    .pages
                    .iter()
                    .find(|p| p.page == *page)
                    .with_context(|| format!("{page} has no scaffold in scaffold.toml"))
            })
            .collect()
    }

    /// The cast sheets for these characters that exist, and those missing.
    fn sheets(&self, book: &str, figures: &[String]) -> (Vec<PathBuf>, Vec<String>) {
        let Some(dir) = &self.cast else {
            return (Vec::new(), Vec::new());
        };
        let mut found = Vec::new();
        let mut missing = Vec::new();
        for f in figures {
            let name = format!("{f}.png");
            let own = dir.join(book).join(&name);
            let path = if own.exists() { own } else { dir.join(name) };
            if path.exists() {
                found.push(path);
            } else {
                missing.push(f.clone());
            }
        }
        (found, missing)
    }

    /// The pages whose stitched picture has the eggs on it, from
    /// `stitch.toml` beside the pictures the clean flow sends.
    fn stitched_eggs(&self) -> Result<Vec<Page>> {
        let Some(path) = self
            .from
            .as_ref()
            .filter(|_| self.flow == Flow::Clean)
            .map(|f| f.join(STITCH_FILE))
            .filter(|p| p.exists())
        else {
            return Ok(Vec::new());
        };
        let stitched: StitchFile = toml::from_str(&read_text(&path)?)
            .with_context(|| format!("reading {}", path.display()))?;
        Ok(stitched
            .pages
            .iter()
            .filter(|s| s.eggs)
            .map(|s| s.page)
            .collect())
    }

    fn plan_pages(&self, manifest: &Manifest) -> Result<Vec<Planned>> {
        let mut out = Vec::new();
        let eggs = self.stitched_eggs()?;
        for spread in self.pages(manifest)? {
            let id = spread.page.to_string();
            let figures: Vec<String> = spread
                .layers
                .iter()
                .filter_map(|l| l.name.strip_prefix("figure:").map(str::to_owned))
                .collect();
            let picture = match self.flow {
                Flow::Clean => {
                    let Some(from) = &self.from else {
                        bail!("the clean flow needs --from, the folder of stitched pictures");
                    };
                    Some(read_png(&from.join(format!("{id}.png")))?)
                }
                Flow::Whole => Some(read_png(&self.scaffolds.join(&spread.paint))?),
                _ => {
                    let masks = spread
                        .layers
                        .iter()
                        .filter(|l| l.painted && keeps(self.flow, &l.name) && l.coverage > 0.0)
                        .map(|l| read_mask(&self.scaffolds.join(&l.mask)))
                        .collect::<Result<Vec<GrayImage>>>()?;
                    if masks.is_empty() {
                        println!("{id}: nothing for the {} flow, skipped", self.flow);
                        continue;
                    }
                    let paint = read_png(&self.scaffolds.join(&spread.paint))?;
                    Some(masked(&paint, &masks))
                }
            };
            let with_people = matches!(self.flow, Flow::Whole | Flow::Figures | Flow::Clean);
            let (references, missing) = if with_people {
                self.sheets(&manifest.book, &figures)
            } else {
                (Vec::new(), Vec::new())
            };
            if !missing.is_empty() {
                println!("{id}: no approved cast sheet for {}", missing.join(", "));
            }
            let ask = Ask {
                page: Some(spread.page),
                inset: spread
                    .layers
                    .iter()
                    .any(|l| l.name == "diagram" && l.coverage > 0.0),
                who: if with_people {
                    figures.iter().map(|f| title_name(f)).collect()
                } else {
                    Vec::new()
                },
                sheets: figures
                    .iter()
                    .filter(|f| !references.is_empty() && !missing.contains(f))
                    .map(|f| title_name(f))
                    .collect(),
                notes: if with_people {
                    self.note
                        .iter()
                        .filter(|(who, _)| figures.contains(who) || *who == id)
                        .map(|(_, say)| say.clone())
                        .collect()
                } else {
                    Vec::new()
                },
                character: None,
            };
            let part = (self.flow == Flow::Whole).then(|| Part {
                characters: figures
                    .iter()
                    .filter(|f| !missing.contains(f))
                    .cloned()
                    .collect(),
                own: ask
                    .inset
                    .then(|| INSET.to_owned())
                    .into_iter()
                    .chain(ask.notes.iter().cloned())
                    .collect(),
            });
            out.push(Planned {
                id,
                picture,
                references,
                prompt: prompt(self.flow, &ask),
                eggs: eggs.contains(&spread.page),
                part,
            });
        }
        Ok(out)
    }

    /// One sheet per character. Where a scaffold draws the character, the
    /// picture that shows them largest and whole is where the drawing to
    /// start from is taken.
    fn plan_cast(&self, manifest: &Manifest, book: &book::Book) -> Result<Vec<Planned>> {
        let people = described(&book.cast)
            .into_iter()
            .chain(described(&book.humans));
        let renderer = Renderer::new(None);
        let mut out = Vec::new();
        for (figure, name, note) in people {
            if !(self.who.is_empty() || self.who.contains(&figure)) {
                continue;
            }
            let (sheet, _) = self.sheets(&manifest.book, std::slice::from_ref(&figure));
            if !sheet.is_empty() {
                println!("{name}: already has an approved sheet, skipped");
                continue;
            }
            let layer = format!("figure:{figure}");
            let mut best: Option<(&PageEntry, Sitting)> = None;
            let on = self.pose.iter().find(|(who, _)| *who == figure);
            for page in &manifest.pages {
                if on.is_some_and(|(_, p)| *p != page.page) {
                    continue;
                }
                let Some(l) = page
                    .layers
                    .iter()
                    .find(|l| l.name == layer && l.coverage > 0.0)
                else {
                    continue;
                };
                let mask = read_mask(&self.scaffolds.join(&l.mask))?;
                if let Some(s) = sitting(&mask, NOWHERE)
                    && best.is_none_or(|(_, b)| s.score > b.score)
                {
                    best = Some((page, s));
                }
            }
            if let (Some((_, page)), None) = (on, &best) {
                bail!("{name} is not drawn whole on {page}");
            }
            let picture = best
                .map(|(page, s)| {
                    let svg = read_text(&self.scaffolds.join(&page.svg))?;
                    let height = manifest.shape.height;
                    let layer = format!("figure-{figure}");
                    pose(&svg, &layer, s, height, &renderer)
                        .with_context(|| format!("{name} on {}", page.page))
                })
                .transpose()?;
            let notes: Vec<String> = self
                .note
                .iter()
                .filter(|(who, _)| *who == figure)
                .map(|(_, say)| say.clone())
                .collect();
            let part = picture.is_some().then(|| Part {
                characters: Vec::new(),
                own: notes.clone(),
            });
            out.push(Planned {
                id: cast_id(&figure),
                picture,
                references: Vec::new(),
                prompt: prompt(
                    Flow::Cast,
                    &Ask {
                        character: Some((name, note)),
                        notes,
                        ..Ask::default()
                    },
                ),
                eggs: false,
                part,
            });
        }
        Ok(out)
    }
}

fn encode(picture: &RgbaImage) -> Result<Vec<u8>> {
    let mut png = Cursor::new(Vec::new());
    picture
        .write_to(&mut png, ImageFormat::Png)
        .context("encoding a PNG")?;
    Ok(png.into_inner())
}

/// A picture as a `data:` address for the batch page.
fn inline(picture: &RgbaImage) -> Result<String> {
    let bytes = jpeg_at(picture, PAGE_QUALITY)?;
    Ok(format!("data:image/jpeg;base64,{}", STANDARD.encode(bytes)))
}

pub fn jpeg(picture: &RgbaImage) -> Result<Vec<u8>> {
    jpeg_at(picture, UPLOAD_QUALITY)
}

fn jpeg_at(picture: &RgbaImage, quality: u8) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    DynamicImage::ImageRgba8(picture.clone())
        .to_rgb8()
        .write_with_encoder(JpegEncoder::new_with_quality(&mut out, quality))
        .context("encoding a JPEG")?;
    Ok(out)
}

#[expect(
    clippy::disallowed_methods,
    reason = "reads scaffold.toml and books.json"
)]
fn read_text(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}

#[expect(
    clippy::disallowed_methods,
    reason = "reads a scaffold or stitched picture"
)]
fn read_png(path: &Path) -> Result<RgbaImage> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    Ok(image::load_from_memory(&bytes)
        .with_context(|| format!("decoding {}", path.display()))?
        .to_rgba8())
}

#[expect(clippy::disallowed_methods, reason = "reads a stitched spread's seams")]
fn read_bytes(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).with_context(|| format!("reading {}", path.display()))
}

#[expect(clippy::disallowed_methods, reason = "reads a layer's mask")]
fn read_mask(path: &Path) -> Result<GrayImage> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    crate::scaffold::render::read_mask(&bytes)
        .with_context(|| format!("decoding {}", path.display()))
}

#[expect(
    clippy::disallowed_methods,
    reason = "writes the batch's files and folders"
)]
fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    let Some(parent) = path.parent() else {
        bail!("{} has no folder", path.display());
    };
    fs::create_dir_all(parent).with_context(|| format!("making {}", parent.display()))?;
    fs::write(path, bytes).with_context(|| format!("writing {}", path.display()))
}
