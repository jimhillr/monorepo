//! `psy-ents art stitch`: put a Pieces spread back together. The plate
//! (scene flow), the figures and the diagram insets come back from their
//! batches; each is laid back on the paint canvas, shown through its
//! scaffold masks, and the eggs go on top. The stitched pictures are what
//! the clean flow sends (`psy-ents art batch --flow clean --from <out>`),
//! with the seams beside them so ingest can tell how much the clean pass
//! changed away from them.

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::Args;
use image::{GrayImage, ImageFormat, RgbaImage, imageops};
use serde::{Deserialize, Serialize};

use crate::commands::art::rounds::Rounds;
use crate::person_seat::UPLOAD;
use crate::record::{RunRecord, Verdict, sha256_hex};
use crate::scaffold::page::Page;
use crate::scaffold::render::{self, Renderer};
use crate::scaffold::{Manifest, PageEntry};
use crate::seat::Flow;
use crate::stitch::{
    Fitted, Piece, Placement, SEAM_RADIUS, composite, coverage, fit, only_layer, seams,
};

/// The stitch record inside the output folder.
pub const STITCH_FILE: &str = "stitch.toml";
/// The seams folder, inside the stitch output and inside a clean batch.
pub const SEAMS: &str = "seams";

#[derive(Debug, Args)]
pub struct Stitch {
    /// The book's scaffold folder, the one holding `scaffold.toml`.
    #[arg(long)]
    scaffolds: PathBuf,
    /// The scene batch folder, ingested: the plates.
    #[arg(long)]
    plate: PathBuf,
    /// The figures batch folder, ingested. Needed for spreads with someone
    /// in them.
    #[arg(long)]
    figures: Option<PathBuf>,
    /// The diagram batch folder, ingested. Needed for spreads with a
    /// diagram.
    #[arg(long)]
    diagram: Option<PathBuf>,
    /// Only these: a spread's number, `front` or `back`; everything the
    /// plate batch has when left out.
    #[arg(long, value_delimiter = ',')]
    pages: Vec<Page>,
    /// Which try to use, as `<flow>:<page>=<try>` (`figures:2=3`,
    /// `figures:front=1`).
    /// Otherwise the one the review passed (needs --runs), or else the
    /// latest. Repeat for more.
    #[arg(long = "pick")]
    picks: Vec<String>,
    /// Where run records are, to use the tries the review passed.
    #[arg(long)]
    runs: Option<PathBuf>,
    /// Extra fonts for the eggs layer, if it has any words.
    #[arg(long)]
    fonts: Option<PathBuf>,
    /// Where stitched books go; a folder per book is made inside.
    #[arg(long, default_value = "target/psy-ents/stitched")]
    out: PathBuf,
}

/// `stitch.toml`: what each stitched spread is made of.
#[derive(Debug, Serialize, Deserialize)]
pub struct StitchFile {
    pub book: String,
    #[serde(rename = "page")]
    pub pages: Vec<StitchedPage>,
}

/// One stitched spread or cover.
#[derive(Debug, Serialize, Deserialize)]
pub struct StitchedPage {
    pub page: Page,
    pub picture: String,
    pub sha256: String,
    pub seams: String,
    /// Share of the canvas within the seams.
    pub seam_share: f64,
    /// Share of the canvas no piece reached (left as paper).
    pub gaps: f64,
    /// Whether the eggs were laid on top.
    pub eggs: bool,
    #[serde(rename = "piece")]
    pub pieces: Vec<PieceRecord>,
}

/// One piece of a stitched spread.
#[derive(Debug, Serialize, Deserialize)]
pub struct PieceRecord {
    pub flow: Flow,
    /// Which layers it shows through: `all`, or layer names.
    pub through: Vec<String>,
    pub r#try: u32,
    pub sha256: String,
    pub placement: Placement,
    /// How alike its layout and its upload's are, -1 to 1.
    pub score: f64,
}

/// The upload and the chosen try for an item, over every round, if it has
/// any try: the one asked for, else the one the review passed, else the
/// latest.
fn pick(
    rounds: &Rounds,
    id: &str,
    want: Option<u32>,
    run: Option<&RunRecord>,
) -> Result<Option<(RgbaImage, u32, Vec<u8>)>> {
    let mut tries = rounds.tries(id)?;
    let passed = run
        .and_then(|r| r.item(rounds.first().file.flow, id))
        .and_then(|i| i.tries.iter().rev().find(|t| t.verdict == Verdict::Pass))
        .map(|t| t.number);
    let chosen = match want.or(passed) {
        Some(n) => tries.into_iter().find(|(t, ..)| *t == n).with_context(|| {
            format!(
                "{id} has no try {n} in {}",
                rounds.first().dir.join("results").display()
            )
        })?,
        None => match tries.pop() {
            Some(t) => t,
            None => return Ok(None),
        },
    };
    let (n, path, round, item) = chosen;
    let sent = read_picture(&round.folder(item).join(UPLOAD))?;
    Ok(Some((sent, n, read_bytes(&path)?)))
}

/// `<flow>:<page>=<try>`.
fn parse_pick(text: &str) -> Result<(Flow, Page, u32)> {
    let bad = || format!("--pick {text:?}: use <flow>:<page>=<try>, like figures:2=3");
    let (flow, rest) = text.split_once(':').with_context(bad)?;
    let (page, n) = rest.split_once('=').with_context(bad)?;
    let flow =
        <Flow as clap::ValueEnum>::from_str(flow, true).map_err(|_| anyhow::anyhow!(bad()))?;
    Ok((
        flow,
        page.trim().parse().with_context(bad)?,
        n.trim().parse().with_context(bad)?,
    ))
}

impl Stitch {
    /// Stitch every chosen spread and write the pictures, seams and record.
    ///
    /// # Errors
    ///
    /// When an input is missing or unreadable, a spread lacks a piece it
    /// needs, or a file can't be written.
    pub fn run(self) -> Result<()> {
        let manifest: Manifest = toml::from_str(&read_text(&self.scaffolds.join("scaffold.toml"))?)
            .context("reading scaffold.toml")?;
        let picks = self
            .picks
            .iter()
            .map(|p| parse_pick(p))
            .collect::<Result<Vec<_>>>()?;
        let plate = Rounds::open_flow(&self.plate, Flow::Scene)?;
        let figures = self
            .figures
            .as_deref()
            .map(|d| Rounds::open_flow(d, Flow::Figures))
            .transpose()?;
        let diagram = self
            .diagram
            .as_deref()
            .map(|d| Rounds::open_flow(d, Flow::Diagram))
            .transpose()?;
        let run = self
            .runs
            .as_deref()
            .map(|runs| RunRecord::open(runs, &manifest.book, &plate.first().file.date))
            .transpose()?;
        let renderer = Renderer::new(self.fonts.clone());
        let dir = self.out.join(&manifest.book);
        let mut record = StitchFile {
            book: manifest.book.clone(),
            pages: Vec::new(),
        };
        for page in &manifest.pages {
            let id = page.page.to_string();
            let chosen = if self.pages.is_empty() {
                !plate.of(&id).is_empty()
            } else {
                self.pages.contains(&page.page)
            };
            if !chosen {
                continue;
            }
            let want = |flow: Flow| {
                picks
                    .iter()
                    .find(|(f, p, _)| *f == flow && *p == page.page)
                    .map(|(_, _, n)| *n)
            };
            let job = Job {
                scaffolds: &self.scaffolds,
                page,
                id: &id,
                renderer: &renderer,
                run: run.as_ref(),
            };
            let made = job.stitch(&plate, figures.as_ref(), diagram.as_ref(), &want)?;
            let png = encode(&made.picture)?;
            let mut seam_png = Cursor::new(Vec::new());
            made.seams.write_to(&mut seam_png, ImageFormat::Png)?;
            let picture = format!("{id}.png");
            let seam_path = format!("{SEAMS}/{id}.png");
            write(&dir.join(&picture), &png)?;
            write(&dir.join(&seam_path), &seam_png.into_inner())?;
            println!(
                "{id}: {} pieces, seams {:.1}%, gaps {:.1}%{}",
                made.pieces.len(),
                made.seam_share * 100.0,
                made.gaps * 100.0,
                if made.eggs { ", eggs on top" } else { "" }
            );
            if made.gaps > 0.0 {
                println!(
                    "{id}: a piece came back painting only the middle; the clean pass fills the edges"
                );
            }
            record.pages.push(StitchedPage {
                page: page.page,
                sha256: sha256_hex(&png),
                picture,
                seams: seam_path,
                seam_share: round(made.seam_share),
                gaps: round(made.gaps),
                eggs: made.eggs,
                pieces: made.pieces,
            });
        }
        if record.pages.is_empty() {
            bail!("no spread to stitch: is the scene batch ingested?");
        }
        write(&dir.join(STITCH_FILE), toml::to_string(&record)?.as_bytes())?;
        println!(
            "{} pictures stitched in {}; next: psy-ents art batch --flow clean --from {}",
            record.pages.len(),
            dir.display(),
            dir.display()
        );
        Ok(())
    }
}

/// One spread's stitch.
struct Job<'a> {
    scaffolds: &'a Path,
    page: &'a PageEntry,
    id: &'a str,
    renderer: &'a Renderer,
    run: Option<&'a RunRecord>,
}

/// A stitched spread before it is written.
struct Made {
    picture: RgbaImage,
    seams: GrayImage,
    seam_share: f64,
    gaps: f64,
    eggs: bool,
    pieces: Vec<PieceRecord>,
}

impl Job<'_> {
    /// The masks of the spread's layers that `keep` names and that draw
    /// something, merged into one.
    fn mask(&self, keep: impl Fn(&str) -> bool) -> Result<Option<(GrayImage, Vec<String>)>> {
        let mut merged: Option<GrayImage> = None;
        let mut names = Vec::new();
        for layer in &self.page.layers {
            if !keep(&layer.name) || layer.coverage <= 0.0 {
                continue;
            }
            let mask = render::read_mask(&read_bytes(&self.scaffolds.join(&layer.mask))?)
                .with_context(|| format!("decoding {}", layer.mask))?;
            names.push(layer.name.clone());
            merged = Some(match merged {
                None => mask,
                Some(mut m) => {
                    for (a, b) in m.pixels_mut().zip(mask.pixels()) {
                        a.0[0] = a.0[0].max(b.0[0]);
                    }
                    m
                }
            });
        }
        Ok(merged.map(|m| (m, names)))
    }

    /// One flow's chosen picture, fitted to the canvas.
    fn piece(
        &self,
        batch: Option<&Rounds>,
        flow: Flow,
        want: Option<u32>,
    ) -> Result<(Fitted, u32, String)> {
        let Some(batch) = batch else {
            bail!(
                "{}: has {flow} layers, so it needs --{}",
                self.id,
                if flow == Flow::Scene {
                    "plate"
                } else {
                    flow.name()
                }
            );
        };
        let Some((sent, n, bytes)) = pick(batch, self.id, want, self.run)? else {
            bail!(
                "{}: no {flow} picture in {}; ingest it first",
                self.id,
                batch.last().dir.join("results").display()
            );
        };
        let result = image::load_from_memory(&bytes)
            .with_context(|| format!("decoding {} {flow} try {n}", self.id))?
            .to_rgba8();
        let fitted = fit(&result, &sent);
        if fitted.score < crate::ingest::MIN_SCORE {
            println!(
                "{}: the {flow} try {n} looks little like its upload (layout {:.2})",
                self.id, fitted.score
            );
        }
        Ok((fitted, n, sha256_hex(&bytes)))
    }

    fn stitch(
        &self,
        plate: &Rounds,
        figures: Option<&Rounds>,
        diagram: Option<&Rounds>,
        want: &dyn Fn(Flow) -> Option<u32>,
    ) -> Result<Made> {
        let (plate_fit, plate_try, plate_sha) =
            self.piece(Some(plate), Flow::Scene, want(Flow::Scene))?;
        let (width, height) = plate_fit.picture.dimensions();
        let figure_mask = self.mask(|n| n.starts_with("figure:"))?;
        let front_mask = self.mask(|n| n == "front")?;
        let diagram_mask = self.mask(|n| n == "diagram")?;
        let figure_fit = figure_mask
            .as_ref()
            .map(|_| self.piece(figures, Flow::Figures, want(Flow::Figures)))
            .transpose()?;
        let diagram_fit = diagram_mask
            .as_ref()
            .map(|_| self.piece(diagram, Flow::Diagram, want(Flow::Diagram)))
            .transpose()?;

        // Bottom first: the plate, the figures through their masks, the
        // scenery in front of them from the plate, then the insets.
        let mut pieces = vec![Piece {
            picture: &plate_fit.picture,
            mask: None,
        }];
        let mut records = vec![record(
            Flow::Scene,
            vec!["all".into()],
            &plate_fit,
            plate_try,
            &plate_sha,
        )];
        if let (Some((mask, names)), Some((fitted, n, sha))) = (&figure_mask, &figure_fit) {
            pieces.push(Piece {
                picture: &fitted.picture,
                mask: Some(mask),
            });
            records.push(record(Flow::Figures, names.clone(), fitted, *n, sha));
        }
        if let Some((mask, names)) = &front_mask {
            pieces.push(Piece {
                picture: &plate_fit.picture,
                mask: Some(mask),
            });
            records.push(record(
                Flow::Scene,
                names.clone(),
                &plate_fit,
                plate_try,
                &plate_sha,
            ));
        }
        if let (Some((mask, names)), Some((fitted, n, sha))) = (&diagram_mask, &diagram_fit) {
            pieces.push(Piece {
                picture: &fitted.picture,
                mask: Some(mask),
            });
            records.push(record(Flow::Diagram, names.clone(), fitted, *n, sha));
        }
        let mut stitched = composite(width, height, &pieces);
        let seam = seams(&stitched.source, SEAM_RADIUS);
        let eggs = self.eggs(width, height)?;
        if let Some(eggs) = &eggs {
            imageops::overlay(&mut stitched.picture, eggs, 0, 0);
        }
        Ok(Made {
            picture: stitched.picture,
            seam_share: coverage(&seam),
            seams: seam,
            gaps: stitched.gaps,
            eggs: eggs.is_some(),
            pieces: records,
        })
    }

    /// The eggs layer alone, rendered from the layered scaffold SVG, if the
    /// spread has eggs. They are never painted by the model (decision 0002
    /// point 1), so they go on top as the kit drew them.
    fn eggs(&self, width: u32, height: u32) -> Result<Option<RgbaImage>> {
        let has = self
            .page
            .layers
            .iter()
            .any(|l| l.name == "eggs" && l.coverage > 0.0);
        if !has {
            return Ok(None);
        }
        let svg = read_text(&self.scaffolds.join(&self.page.svg))?;
        let pixmap = self
            .renderer
            .render(&only_layer(&svg, "eggs"), width, height, None)?;
        Ok(Some(render::rgba(&pixmap)?))
    }
}

fn record(flow: Flow, through: Vec<String>, fitted: &Fitted, n: u32, sha: &str) -> PieceRecord {
    PieceRecord {
        flow,
        through,
        r#try: n,
        sha256: sha.to_owned(),
        placement: fitted.placement,
        score: round(fitted.score),
    }
}

fn round(x: f64) -> f64 {
    (x * 10_000.0).round() / 10_000.0
}

fn encode(picture: &RgbaImage) -> Result<Vec<u8>> {
    let mut png = Cursor::new(Vec::new());
    picture
        .write_to(&mut png, ImageFormat::Png)
        .context("encoding a PNG")?;
    Ok(png.into_inner())
}

fn read_picture(path: &Path) -> Result<RgbaImage> {
    Ok(image::load_from_memory(&read_bytes(path)?)
        .with_context(|| format!("decoding {}", path.display()))?
        .to_rgba8())
}

#[expect(
    clippy::disallowed_methods,
    reason = "reads scaffold.toml, batch.toml or the layered SVG"
)]
fn read_text(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}

#[expect(clippy::disallowed_methods, reason = "reads a picture or mask")]
fn read_bytes(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).with_context(|| format!("reading {}", path.display()))
}

#[expect(
    clippy::disallowed_methods,
    reason = "writes the stitched pictures and their folders"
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

    #[test]
    fn picks_read_flow_spread_and_try() -> Result<()> {
        assert_eq!(
            parse_pick("figures:2=3")?,
            (Flow::Figures, Page::Spread(2), 3)
        );
        assert_eq!(
            parse_pick("Scene:12=1")?,
            (Flow::Scene, Page::Spread(12), 1)
        );
        assert_eq!(
            parse_pick("diagram:front=1")?,
            (Flow::Diagram, Page::Front, 1)
        );
        assert!(parse_pick("figures=3").is_err());
        assert!(parse_pick("paint:2=3").is_err());
        Ok(())
    }
}
