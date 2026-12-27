//! `psy-ents art scaffold`: read a book's `books.json` and the drawing kit's
//! SVG for each spread and cover, write one layered SVG for each, its masks, the
//! picture the model is sent, and `scaffold.toml`.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::Args;

use crate::bind::covers;
use crate::bind::lettering::Lettering;
use crate::scaffold::book::{self, Book};
use crate::scaffold::compose::Text;
use crate::scaffold::page::Page;
use crate::scaffold::render::Renderer;
use crate::scaffold::{DRIFT_LIMIT, Manifest, PageScaffold, paint_shape, scaffold_page};

#[derive(Debug, Args)]
pub struct Scaffold {
    /// The manuscript data, `books.json`.
    #[arg(long)]
    books: PathBuf,
    /// The book: its slug (`01-go-climbing` or `go-climbing`) or number.
    #[arg(long)]
    book: String,
    /// The folder of the drawing kit's SVGs, named like the kit's art files:
    /// `NN-spread.svg`, `00-front-cover.svg` and `13-back-cover.svg`.
    #[arg(long)]
    kit: PathBuf,
    /// Only these: a spread's number, `front` or `back`. Every spread and
    /// both covers when left out.
    #[arg(long, value_delimiter = ',')]
    pages: Vec<Page>,
    /// Where the scaffolds go; a folder per book is made inside. Kept out
    /// of git: approved pictures go to Git LFS later, not scaffolds.
    #[arg(long, default_value = "target/psy-ents/scaffolds")]
    out: PathBuf,
    /// Height of the rendered pictures in pixels; the width follows 16:9.
    #[arg(long, default_value_t = crate::seat::Shape::PAINT.height)]
    height: u32,
    /// A folder of extra fonts; the books' own Fredoka is built in.
    #[arg(long)]
    fonts: Option<PathBuf>,
}

impl Scaffold {
    /// Build and write the scaffolds.
    ///
    /// # Errors
    ///
    /// When a file can't be read or written, the book or a page is
    /// unknown, or a kit SVG can't be split.
    pub fn run(self) -> Result<()> {
        let books = book::parse_books(&read(&self.books)?)?;
        let book = book::find(&books, &self.book)?;
        let pages: Vec<Page> = if self.pages.is_empty() {
            (1..=book.spreads.len())
                .map(Page::Spread)
                .chain(Page::COVERS)
                .collect()
        } else {
            self.pages.clone()
        };
        let letters = Lettering::new()?;
        let shape = paint_shape(self.height);
        let renderer = Renderer::new(self.fonts.clone());
        let dir = self.out.join(&book.slug);
        let mut manifest = Manifest {
            book: book.slug.clone(),
            shape,
            pages: Vec::new(),
        };
        for page in pages {
            let text = match page {
                Page::Spread(number) => Text::Verse(book.spread(number)?),
                Page::Front => Text::Cover {
                    calm: covers::FRONT_WORDS,
                    words: covers::front(book, books.len(), &letters),
                },
                Page::Back => Text::Cover {
                    calm: covers::BACK_WORDS,
                    words: covers::back(book, &letters),
                },
            };
            let kit = read(&self.kit.join(page.kit_file()))?;
            let made = scaffold_page(book, page, text, &kit, shape, &renderer)
                .with_context(|| format!("{} {page}", book.slug))?;
            write_page(&dir, &made)?;
            report(book, &made);
            manifest.pages.push(made.entry());
        }
        let path = dir.join("scaffold.toml");
        write(&path, toml::to_string(&manifest)?.as_bytes())?;
        println!("manifest: {}", path.display());
        Ok(())
    }
}

fn report(book: &Book, made: &PageScaffold) {
    println!(
        "{} {}: {} layers, drift {:.2}%",
        book.slug,
        made.stem(),
        made.masks.len(),
        made.drift * 100.0
    );
    if made.drift > DRIFT_LIMIT {
        println!(
            "  check: the layered file differs from the kit's picture; something may be tagged into a layer that stacks behind"
        );
    }
    if !made.missing.is_empty() {
        println!(
            "  check: the staging note names {}, with no layer here",
            made.missing.join(", ")
        );
    }
    if !made.absent.is_empty() {
        println!("  not here: {}", made.absent.join(", "));
    }
    if !made.unknown.is_empty() {
        println!("  not in the cast: {}", made.unknown.join(", "));
    }
}

fn write_page(dir: &Path, made: &PageScaffold) -> Result<()> {
    write(
        &dir.join(format!("{}.svg", made.stem())),
        made.svg.as_bytes(),
    )?;
    write(&dir.join(format!("{}.png", made.stem())), &made.paint)?;
    for (layer, png, _) in &made.masks {
        write(&dir.join(made.mask_path(layer)), png)?;
    }
    Ok(())
}

#[expect(
    clippy::disallowed_methods,
    reason = "reads books.json and the kit's SVGs"
)]
fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}

#[expect(
    clippy::disallowed_methods,
    reason = "writes the scaffolds and their folders"
)]
fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    let Some(parent) = path.parent() else {
        bail!("{} has no folder", path.display());
    };
    fs::create_dir_all(parent).with_context(|| format!("making {}", parent.display()))?;
    fs::write(path, bytes).with_context(|| format!("writing {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOOKS: &str = r#"[{"n": 1, "slug": "01-go-climbing", "title": "Go Climbing",
      "humans": "Kate (a child who climbs) and Ben (the grown-up)",
      "cast": "Pip (can shrink), with Miss Willow (can peek through time)",
      "spreads": [
        {"word": "", "lines": ["Deep in the woods"], "place": "top right"},
        {"word": "gravity", "lines": ["It pulls all things,", "that's *gravity*."], "place": "top left", "pic": "Pip floats past Kate."}
      ]}]"#;

    const KIT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1325 675">
      <rect width="1325" height="675" fill="#bde"/>
      <g data-layer="figure:Pip"><circle cx="900" cy="500" r="40" fill="#5a3"/></g>
      <g data-layer="front"><rect x="880" y="520" width="60" height="40" fill="#963"/></g>
      <g data-layer="eggs"><circle cx="1200" cy="640" r="8" fill="#c22"/></g>
    </svg>"##;

    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "the test writes its inputs and reads the outputs"
    )]
    fn writes_layered_scaffolds_masks_and_manifest() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let books = dir.path().join("books.json");
        fs::write(&books, BOOKS)?;
        let kit = dir.path().join("kit");
        fs::create_dir_all(&kit)?;
        fs::write(kit.join("02-spread.svg"), KIT)?;
        fs::write(
            kit.join("00-front-cover.svg"),
            KIT.replace("0 0 1325 675", "0 0 675 675")
                .replace("cx=\"900\"", "cx=\"300\""),
        )?;
        let out = dir.path().join("out");
        Scaffold {
            books,
            book: "go-climbing".into(),
            kit,
            pages: vec![Page::Spread(2), Page::Front],
            out: out.clone(),
            height: 90,
            fonts: None,
        }
        .run()?;

        let book = out.join("01-go-climbing");
        let svg = fs::read_to_string(book.join("spread-02.svg"))?;
        roxmltree::Document::parse(&svg)?;
        for label in [
            "scene",
            "figure:pip",
            "front",
            "calm",
            "eggs",
            "words",
            "sides",
            "guides",
        ] {
            assert!(
                svg.contains(&format!(r#"inkscape:label="{label}""#)),
                "{label}"
            );
        }
        let paint = image::open(book.join("spread-02.png"))?;
        assert_eq!((paint.width(), paint.height()), (160, 90));

        let pip = crate::scaffold::render::read_mask(&fs::read(
            book.join("masks/spread-02-figure-pip.png"),
        )?)?;
        // Pip sits at (900, 500) on the spread, 8.28 units a pixel, with 35
        // more above.
        assert!(crate::scaffold::render::is_set(&pip, 109, 65));
        assert!(!crate::scaffold::render::is_set(&pip, 20, 20));

        // The cover is the middle square of the same canvas: 262 + 300, 7.5
        // units a pixel.
        let pip = crate::scaffold::render::read_mask(&fs::read(
            book.join("masks/cover-front-figure-pip.png"),
        )?)?;
        assert_eq!(pip.dimensions(), (160, 90));
        assert!(crate::scaffold::render::is_set(&pip, 75, 67));
        let cover = fs::read_to_string(book.join("cover-front.svg"))?;
        assert!(cover.contains("by Jim Hill"));

        let manifest = fs::read_to_string(book.join("scaffold.toml"))?;
        assert!(manifest.contains(r#"page = "cover-front""#));
        assert!(manifest.contains(r#"book = "01-go-climbing""#));
        assert!(manifest.contains(r#"missing_figures = ["kate"]"#));
        assert!(manifest.contains(r#"absent_figures = ["miss-willow", "ben"]"#));
        assert!(manifest.contains(r#"mask = "masks/spread-02-calm.png""#));
        let drift: f64 = manifest
            .lines()
            .find_map(|l| l.strip_prefix("drift = "))
            .unwrap_or("1")
            .parse()?;
        assert!(drift < DRIFT_LIMIT, "drift {drift}");
        Ok(())
    }

    #[test]
    #[expect(clippy::disallowed_methods, reason = "the test writes its inputs")]
    fn names_a_missing_kit_file() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let books = dir.path().join("books.json");
        fs::write(&books, BOOKS)?;
        let err = Scaffold {
            books,
            book: "1".into(),
            kit: dir.path().join("none"),
            pages: vec![Page::Spread(1)],
            out: dir.path().join("out"),
            height: 90,
            fonts: None,
        }
        .run()
        .err()
        .map_or_default(|e| e.to_string());
        assert!(err.contains("01-spread.svg"), "{err}");
        Ok(())
    }
}
