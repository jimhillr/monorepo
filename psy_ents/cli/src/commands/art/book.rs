//! `psy-ents art book`: take the pictures the check step passed, lay the
//! vector layers and the words over them, and write the book's three PDFs.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::Arc;

use anyhow::{Context, Error, Result, anyhow, bail};
use clap::Args;
use image::{RgbImage, RgbaImage};
use serde::Serialize;

use super::check::PAINT;
use super::files::{read_bytes, read_picture, read_text, write};
use super::rounds::Rounds;
use crate::batch::{described, spread_id, title_name};
use crate::bind::layers::Overlay;
use crate::bind::lettering::Lettering;
use crate::bind::pdf::{self, Pictures};
use crate::bind::sheets::{BACK, FRONT, Sheet, Story, Volume};
use crate::bind::{Side, covers, endpages, layers, pictures, verse};
use crate::record::{RunRecord, sha256_hex};
use crate::review::{Standing, standing};
use crate::scaffold::Manifest;
use crate::scaffold::book::{self, Book as Manuscript, calm_rect};
use crate::scaffold::render::{Renderer, read_mask};
use crate::seat::Flow;

/// What the book was made of, beside the PDFs.
pub const BOOK_FILE: &str = "book.toml";

#[derive(Debug, Args)]
pub struct Book {
    /// The manuscript data, `books.json`.
    #[arg(long)]
    books: PathBuf,
    /// The book's scaffold folder, the one holding `scaffold.toml`.
    #[arg(long)]
    scaffolds: PathBuf,
    /// A checked whole or clean batch to take passed pictures from; any
    /// round will do. Repeat it: a later one wins, so name clean after whole.
    #[arg(long = "batch", requires = "runs")]
    batches: Vec<PathBuf>,
    /// Where run records are; the same folder the batches used.
    #[arg(long)]
    runs: Option<PathBuf>,
    /// Make a draft: a spread with no passed picture gets its scaffold's.
    #[arg(long)]
    draft: bool,
    /// The front cover's picture: a file, or a page of a spread (`2:right`).
    #[arg(long, default_value = "2:right")]
    front: CoverArt,
    /// The back cover's picture, as for `--front`.
    #[arg(long, default_value = "1:left")]
    back: CoverArt,
    /// A small SVG of one hidden thing, the Meet page's quiet clue, its feet
    /// at (0, 0).
    #[arg(long)]
    clue: Option<PathBuf>,
    /// Where the books go; a folder per book is made inside. Kept out of
    /// git: an approved book goes to Git LFS.
    #[arg(long, default_value = "target/psy-ents/books")]
    out: PathBuf,
}

/// Where a cover's picture comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
enum CoverArt {
    Page(usize, Side),
    File(PathBuf),
}

impl FromStr for CoverArt {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        let page = text.split_once(':').and_then(|(number, side)| {
            let side = match side {
                "left" => Side::Left,
                "right" => Side::Right,
                _ => return None,
            };
            Some(Self::Page(number.parse().ok()?, side))
        });
        Ok(page.unwrap_or_else(|| Self::File(text.into())))
    }
}

/// Where a spread's picture came from, for `book.toml`.
#[derive(Clone, Debug, Serialize)]
struct Source {
    id: String,
    /// The flow and the date of the run, or `scaffold` in a draft.
    from: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    r#try: Option<u32>,
    /// The paint layer's hash.
    sha256: String,
}

/// `book.toml`.
#[derive(Debug, Serialize)]
struct Made {
    book: String,
    draft: bool,
    files: BTreeMap<String, String>,
    #[serde(rename = "spread")]
    spreads: Vec<Source>,
}

/// A passed picture on the paint canvas.
struct Passed {
    path: PathBuf,
    from: String,
    number: u32,
}

/// Every spread's paint layer, and where it came from.
struct Painted {
    layers: Vec<RgbaImage>,
    sources: Vec<Source>,
}

impl Book {
    /// Build the book.
    ///
    /// # Errors
    ///
    /// When an input is missing or unreadable, a spread has no passed
    /// picture (without `--draft`), or a file can't be written.
    pub fn run(self) -> Result<()> {
        let manifest: Manifest = toml::from_str(&read_text(&self.scaffolds.join("scaffold.toml"))?)
            .context("reading scaffold.toml")?;
        let books = book::parse_books(&read_text(&self.books)?)?;
        let book = book::find(&books, &manifest.book)?;
        let letters = Lettering::new()?;
        check_letters(&books, book, &letters)?;

        let painted = self.painted(&manifest, book)?;
        let draft = painted.sources.iter().any(|s| s.r#try.is_none());
        let mut images = Pictures::new();
        let mut spreads = Vec::new();
        for (source, paint) in painted.sources.iter().zip(&painted.layers) {
            let picture = pictures::spread(paint).with_context(|| source.id.clone())?;
            keep(&mut images, &source.id, &picture)?;
            spreads.push(picture);
        }
        keep(&mut images, FRONT, &cover(&self.front, &spreads)?)?;
        keep(&mut images, BACK, &cover(&self.back, &spreads)?)?;
        let sitters = self.portraits(&manifest, book, &painted.layers, &mut images)?;

        let clue = self.clue.as_deref().map(read_clue).transpose()?;
        if clue.is_none() {
            println!("no --clue: the Meet page has no clue to a hidden thing");
        }
        let volume = Volume {
            title: book.title.clone(),
            front: covers::front(book, books.len(), &letters),
            story: self.story(&manifest, book, &letters, &mut images)?,
            meet: endpages::meet(book, &sitters, clue.as_deref(), &letters)?,
            more: endpages::more(&books, book),
            back: covers::back(book),
        };
        self.write(book, &volume, &images, &letters, draft, painted.sources)
    }

    /// The pictures the review passed, by item.
    fn passed(&self, slug: &str) -> Result<BTreeMap<String, Passed>> {
        let mut out = BTreeMap::new();
        let Some(runs) = &self.runs else {
            return Ok(out);
        };
        for batch in &self.batches {
            let rounds = Rounds::open(batch)?;
            let first = &rounds.first().file;
            if first.book != slug {
                bail!("{} is for {}, not {slug}", batch.display(), first.book);
            }
            if !matches!(first.flow, Flow::Whole | Flow::Clean) {
                bail!(
                    "{} is a {} batch; a book is made from whole and clean ones",
                    batch.display(),
                    first.flow
                );
            }
            let run = RunRecord::open(runs, slug, &first.date)?;
            let paint = rounds.check_dir().join(PAINT);
            for id in rounds.ids() {
                let stands = run
                    .item(first.flow, &id)
                    .map(|item| standing(item, 0, u32::MAX));
                if let Some(Standing::Passed(number)) = stands {
                    out.insert(
                        id.clone(),
                        Passed {
                            path: paint.join(format!("{id}.png")),
                            from: format!("{} {}", first.flow, first.date),
                            number,
                        },
                    );
                }
            }
        }
        Ok(out)
    }

    /// Every spread's paint layer, in order.
    fn painted(&self, manifest: &Manifest, book: &Manuscript) -> Result<Painted> {
        let passed = self.passed(&book.slug)?;
        let numbers = 1..=book.spreads.len();
        let missing: Vec<String> = numbers
            .clone()
            .map(spread_id)
            .filter(|id| !passed.contains_key(id))
            .collect();
        if !missing.is_empty() {
            let list = missing.join(", ");
            if !self.draft {
                bail!("no passed picture for {list}; add --draft to use the scaffold's");
            }
            println!("draft: the scaffold's picture stands in for {list}");
        }
        let mut out = Painted {
            layers: Vec::new(),
            sources: Vec::new(),
        };
        for number in numbers {
            let id = spread_id(number);
            let (path, from, r#try) = match passed.get(&id) {
                Some(p) => (p.path.clone(), p.from.clone(), Some(p.number)),
                None => (
                    self.scaffolds.join(&entry(manifest, number)?.paint),
                    "scaffold".to_owned(),
                    None,
                ),
            };
            out.sources.push(Source {
                id,
                from,
                r#try,
                sha256: sha256_hex(&read_bytes(&path)?),
            });
            out.layers.push(read_picture(&path)?);
        }
        Ok(out)
    }

    /// Cut each psy-ent's portrait from the spread that shows them best.
    /// Returns who has one.
    fn portraits(
        &self,
        manifest: &Manifest,
        book: &Manuscript,
        paint: &[RgbaImage],
        images: &mut Pictures,
    ) -> Result<Vec<String>> {
        let mut found = Vec::new();
        for (who, ..) in described(&book.cast) {
            let layer = format!("figure:{who}");
            let mut best: Option<(pictures::Sitting, &RgbaImage)> = None;
            for (i, picture) in paint.iter().enumerate() {
                let entry = entry(manifest, i + 1)?;
                let Some(mask) = entry.layers.iter().find(|l| l.name == layer) else {
                    continue;
                };
                let mask = read_mask(&read_bytes(&self.scaffolds.join(&mask.mask))?)?;
                if mask.dimensions() != picture.dimensions() {
                    bail!(
                        "spread {}: the paint and {layer}'s mask differ in size",
                        i + 1
                    );
                }
                if let Some(s) = pictures::sitting(&mask, calm_rect(&book.spreads[i]))
                    && best.is_none_or(|(b, _)| s.score > b.score)
                {
                    best = Some((s, picture));
                }
            }
            if let Some((sitting, picture)) = best {
                keep(
                    images,
                    &endpages::portrait(&who),
                    &pictures::portrait(picture, sitting),
                )?;
                found.push(who);
            } else {
                println!(
                    "no layer for {} on any spread: no portrait",
                    title_name(&who)
                );
            }
        }
        Ok(found)
    }

    fn story(
        &self,
        manifest: &Manifest,
        book: &Manuscript,
        letters: &Lettering,
        images: &mut Pictures,
    ) -> Result<Vec<Story>> {
        let mut out = Vec::new();
        for (i, spread) in book.spreads.iter().enumerate() {
            let number = i + 1;
            let svg = read_text(&self.scaffolds.join(&entry(manifest, number)?.svg))?;
            let verse = verse::lay_out(spread, letters);
            if verse.crosses_fold() {
                println!("check: spread {number}: the fold cuts through the verse");
            }
            out.push(Story {
                number,
                over: layers::overlay(&svg).with_context(|| spread_id(number))?,
                verse,
            });
        }
        flatten(&mut out, images)?;
        Ok(out)
    }

    fn write(
        &self,
        book: &Manuscript,
        volume: &Volume,
        images: &Pictures,
        letters: &Lettering,
        draft: bool,
        spreads: Vec<Source>,
    ) -> Result<()> {
        // A draft never sits where a finished book would.
        let name = if draft {
            format!("{}-draft", book.slug)
        } else {
            book.slug.clone()
        };
        let dir = self.out.join(&name);
        let mut files = BTreeMap::new();
        let kinds: [(&str, Vec<Sheet>); 3] = [
            ("", volume.pages()),
            ("-spreads", volume.spreads()),
            ("-booklet", volume.booklet()),
        ];
        for (kind, sheets) in kinds {
            let bytes = pdf::write(&book.title, &sheets, images, letters)
                .with_context(|| format!("{name}{kind}.pdf"))?;
            let file = format!("{name}{kind}.pdf");
            write(&dir.join(&file), &bytes)?;
            println!("{}: {} pages", dir.join(&file).display(), sheets.len());
            files.insert(file, sha256_hex(&bytes));
        }
        let made = Made {
            book: book.slug.clone(),
            draft,
            files,
            spreads,
        };
        write(&dir.join(BOOK_FILE), toml::to_string(&made)?.as_bytes())
    }
}

/// Turn the overlays that use a filter into pictures, all at once: each
/// takes seconds.
fn flatten(story: &mut [Story], images: &mut Pictures) -> Result<()> {
    let renderer = Renderer::new(None);
    let flat = std::thread::scope(|scope| {
        let work: Vec<_> = story
            .iter()
            .map(|s| scope.spawn(|| s.over.flat(&renderer)))
            .collect();
        work.into_iter()
            .map(|w| {
                w.join()
                    .map_err(|_| anyhow!("drawing an overlay stopped"))?
            })
            .collect::<Result<Vec<_>>>()
    })?;
    for (story, flat) in story.iter_mut().zip(flat) {
        if let Some(flat) = flat {
            let name = format!("over-{}", spread_id(story.number));
            story.over = Overlay::showing(&name, flat.at);
            images.insert(name, Arc::new(flat.png));
        }
    }
    Ok(())
}

fn entry(manifest: &Manifest, number: usize) -> Result<&crate::scaffold::SpreadEntry> {
    manifest
        .spreads
        .iter()
        .find(|s| s.number == number)
        .with_context(|| format!("scaffold.toml has no spread {number}; scaffold the whole book"))
}

fn keep(images: &mut Pictures, name: &str, picture: &RgbImage) -> Result<()> {
    images.insert(name.to_owned(), Arc::new(pictures::jpeg(picture)?));
    Ok(())
}

fn cover(art: &CoverArt, spreads: &[RgbImage]) -> Result<RgbImage> {
    match art {
        CoverArt::File(path) => Ok(pictures::cover(&read_picture(path)?)),
        CoverArt::Page(number, side) => {
            let spread = number
                .checked_sub(1)
                .and_then(|i| spreads.get(i))
                .with_context(|| format!("a cover asks for spread {number}, which isn't there"))?;
            Ok(pictures::page(spread, *side))
        }
    }
}

/// The clue's drawing, as a nested SVG so it keeps its own coordinates.
fn read_clue(path: &Path) -> Result<String> {
    let svg = read_text(path)?;
    let doc =
        roxmltree::Document::parse(&svg).with_context(|| format!("reading {}", path.display()))?;
    Ok(svg[doc.root_element().range()].to_owned())
}

/// Every word that will be set must have its letters in the font.
fn check_letters(books: &[Manuscript], book: &Manuscript, letters: &Lettering) -> Result<()> {
    letters.check(&book.cast)?;
    for b in books {
        letters.check(&b.title)?;
    }
    for spread in &book.spreads {
        letters.check(&spread.word)?;
        for line in &spread.lines {
            letters.check(line)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cover_is_a_page_or_a_file() -> Result<()> {
        assert_eq!(
            "2:right".parse::<CoverArt>()?,
            CoverArt::Page(2, Side::Right)
        );
        assert_eq!(
            "12:left".parse::<CoverArt>()?,
            CoverArt::Page(12, Side::Left)
        );
        assert_eq!(
            "covers/front.png".parse::<CoverArt>()?,
            CoverArt::File("covers/front.png".into())
        );
        assert!(cover(&CoverArt::Page(0, Side::Left), &[]).is_err());
        Ok(())
    }
}
