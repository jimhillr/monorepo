//! `psy-ents art batch`: turn a book's scaffolds (and, for later passes,
//! approved cast sheets or stitched pictures) into a numbered folder per
//! item and one page for Jim to follow, and note each item in the run
//! record as handed to him.

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::Args;
use image::{GrayImage, ImageFormat, RgbaImage};

use crate::batch::{
    Ask, BatchFile, BatchItem, cast_id, described, dir_name, keeps, masked, page, prompt,
    spread_id, title_name,
};
use crate::commands::art::stitch::{SEAMS, STITCH_FILE, StitchFile};
use crate::person_seat::{App, PROMPT, PersonSeat, UPLOAD, folder_name, reference_name};
use crate::record::RunRecord;
use crate::scaffold::book;
use crate::scaffold::{Manifest, SpreadEntry};
use crate::seat::{Flow, ImageSeat, Item};

/// The batch's own record inside its folder.
pub const BATCH_FILE: &str = "batch.toml";
/// The page Jim follows inside the batch folder.
pub const PAGE: &str = "batch.md";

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
    /// Only these spreads (counted from 1); every scaffolded spread when
    /// left out. Not used by the cast flow.
    #[arg(long, value_delimiter = ',')]
    spreads: Vec<usize>,
    /// The manuscript data, `books.json`: the book's title and, for the
    /// cast flow, who is in it and what each character is like.
    #[arg(long)]
    books: Option<PathBuf>,
    /// Approved cast sheets, one `<character>.png` each (`miss-willow.png`),
    /// attached to every item that character is in.
    #[arg(long)]
    cast: Option<PathBuf>,
    /// For the clean flow: the stitched pictures, `spread-NN.png`.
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

/// One item before it is handed off.
pub struct Planned {
    pub id: String,
    pub picture: Option<RgbaImage>,
    pub references: Vec<PathBuf>,
    pub prompt: String,
    /// Whether the picture has the eggs on it.
    pub eggs: bool,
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
    for (i, plan) in planned.into_iter().enumerate() {
        let folder = seat.next_folder(&plan.id);
        let picture = match &plan.picture {
            Some(p) => {
                let path = folder.join(UPLOAD);
                write(&path, &encode(p)?)?;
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
        });
    }
    write(&dir.join(BATCH_FILE), toml::to_string(batch)?.as_bytes())?;
    write(&dir.join(PAGE), page(batch).as_bytes())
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
            self.plan_spreads(&manifest)?
        };
        if planned.is_empty() {
            bail!(
                "nothing to paint in the {} flow for these spreads",
                self.flow
            );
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

    fn spreads<'a>(&self, manifest: &'a Manifest) -> Result<Vec<&'a SpreadEntry>> {
        if self.spreads.is_empty() {
            return Ok(manifest.spreads.iter().collect());
        }
        self.spreads
            .iter()
            .map(|n| {
                manifest
                    .spreads
                    .iter()
                    .find(|s| s.number == *n)
                    .with_context(|| format!("spread {n} has no scaffold in scaffold.toml"))
            })
            .collect()
    }

    /// The cast sheets for these characters that exist, and those missing.
    fn sheets(&self, figures: &[String]) -> (Vec<PathBuf>, Vec<String>) {
        let Some(dir) = &self.cast else {
            return (Vec::new(), Vec::new());
        };
        let mut found = Vec::new();
        let mut missing = Vec::new();
        for f in figures {
            let path = dir.join(format!("{f}.png"));
            if path.exists() {
                found.push(path);
            } else {
                missing.push(f.clone());
            }
        }
        (found, missing)
    }

    /// The spreads whose stitched picture has the eggs on it, from
    /// `stitch.toml` beside the pictures the clean flow sends.
    fn stitched_eggs(&self) -> Result<Vec<usize>> {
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
            .spreads
            .iter()
            .filter(|s| s.eggs)
            .map(|s| s.number)
            .collect())
    }

    fn plan_spreads(&self, manifest: &Manifest) -> Result<Vec<Planned>> {
        let mut out = Vec::new();
        let eggs = self.stitched_eggs()?;
        for spread in self.spreads(manifest)? {
            let id = spread_id(spread.number);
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
                self.sheets(&figures)
            } else {
                (Vec::new(), Vec::new())
            };
            if !missing.is_empty() {
                println!("{id}: no approved cast sheet for {}", missing.join(", "));
            }
            let ask = Ask {
                who: if with_people {
                    figures.iter().map(|f| title_name(f)).collect()
                } else {
                    Vec::new()
                },
                sheets: !references.is_empty(),
                character: None,
            };
            out.push(Planned {
                id,
                picture,
                references,
                prompt: prompt(self.flow, &ask),
                eggs: eggs.contains(&spread.number),
            });
        }
        Ok(out)
    }

    /// One sheet per character. Where a scaffold draws the character, the
    /// spread that shows the most of them is cut out and sent as the shape
    /// to keep.
    fn plan_cast(&self, manifest: &Manifest, book: &book::Book) -> Result<Vec<Planned>> {
        let people = described(&book.cast)
            .into_iter()
            .chain(described(&book.humans));
        let mut out = Vec::new();
        for (figure, name, note) in people {
            let layer = format!("figure:{figure}");
            let best = manifest
                .spreads
                .iter()
                .filter_map(|s| {
                    s.layers
                        .iter()
                        .find(|l| l.name == layer && l.coverage > 0.0)
                        .map(|l| (s, l))
                })
                .max_by(|a, b| a.1.coverage.total_cmp(&b.1.coverage));
            let picture = match best {
                Some((spread, l)) => {
                    let paint = read_png(&self.scaffolds.join(&spread.paint))?;
                    let mask = read_mask(&self.scaffolds.join(&l.mask))?;
                    Some(masked(&paint, &[mask]))
                }
                None => None,
            };
            out.push(Planned {
                id: cast_id(&figure),
                picture,
                references: Vec::new(),
                prompt: prompt(
                    Flow::Cast,
                    &Ask {
                        character: Some((name, note)),
                        ..Ask::default()
                    },
                ),
                eggs: false,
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
