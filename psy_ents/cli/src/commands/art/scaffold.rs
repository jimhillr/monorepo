//! `psy-ents art scaffold`: read a book's `books.json` and the drawing kit's
//! SVG for each spread, write one layered SVG per spread, its masks, the
//! picture the model is sent, and `scaffold.toml`.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::Args;

use crate::scaffold::book::{self, Book};
use crate::scaffold::render::Renderer;
use crate::scaffold::{DRIFT_LIMIT, Manifest, SpreadScaffold, paint_shape, scaffold_spread};

#[derive(Debug, Args)]
pub struct Scaffold {
    /// The manuscript data, `books.json`.
    #[arg(long)]
    books: PathBuf,
    /// The book: its slug (`01-go-climbing` or `go-climbing`) or number.
    #[arg(long)]
    book: String,
    /// The folder of the drawing kit's SVGs, one per spread, named
    /// `NN-spread.svg` like the kit's art files (`02-spread.svg`).
    #[arg(long)]
    kit: PathBuf,
    /// Only these spreads (counted from 1); every spread when left out.
    #[arg(long, value_delimiter = ',')]
    spreads: Vec<usize>,
    /// Where the scaffolds go; a folder per book is made inside. Kept out
    /// of git: approved pictures go to Git LFS later, not scaffolds.
    #[arg(long, default_value = "target/psy-ents/scaffolds")]
    out: PathBuf,
    /// Height of the rendered pictures in pixels; the width follows 21:9.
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
    /// When a file can't be read or written, the book or a spread is
    /// unknown, or a kit SVG can't be split.
    pub fn run(self) -> Result<()> {
        let books = book::parse_books(&read(&self.books)?)?;
        let book = book::find(&books, &self.book)?;
        let numbers: Vec<usize> = if self.spreads.is_empty() {
            (1..=book.spreads.len()).collect()
        } else {
            self.spreads.clone()
        };
        let shape = paint_shape(self.height);
        let renderer = Renderer::new(self.fonts.clone());
        let dir = self.out.join(&book.slug);
        let mut manifest = Manifest {
            book: book.slug.clone(),
            shape,
            spreads: Vec::new(),
        };
        for number in numbers {
            let spread = book.spread(number)?;
            let kit = read(&self.kit.join(format!("{number:02}-spread.svg")))?;
            let made = scaffold_spread(book, number, spread, &kit, shape, &renderer)
                .with_context(|| format!("{} spread {number}", book.slug))?;
            write_spread(&dir, &made)?;
            report(book, &made);
            manifest.spreads.push(made.entry());
        }
        let path = dir.join("scaffold.toml");
        write(&path, toml::to_string(&manifest)?.as_bytes())?;
        println!("manifest: {}", path.display());
        Ok(())
    }
}

fn report(book: &Book, made: &SpreadScaffold) {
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
        println!("  not on this spread: {}", made.absent.join(", "));
    }
    if !made.unknown.is_empty() {
        println!("  not in the cast: {}", made.unknown.join(", "));
    }
}

fn write_spread(dir: &Path, made: &SpreadScaffold) -> Result<()> {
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
        let out = dir.path().join("out");
        Scaffold {
            books,
            book: "go-climbing".into(),
            kit,
            spreads: vec![2],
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
        assert_eq!((paint.width(), paint.height()), (210, 90));

        let pip = crate::scaffold::render::read_mask(&fs::read(
            book.join("masks/spread-02-figure-pip.png"),
        )?)?;
        // Pip sits at (900, 500) on the spread: x = (125 + 900) / 1575 * 210.
        assert!(crate::scaffold::render::is_set(&pip, 137, 67));
        assert!(!crate::scaffold::render::is_set(&pip, 20, 20));

        let manifest = fs::read_to_string(book.join("scaffold.toml"))?;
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
            spreads: vec![1],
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
