//! `psy-ents art scaffold`, the first pipeline step (`psy_ents` decision
//! 0002 point 1): a book's manuscript and the drawing kit's SVG for each
//! spread and cover become one layered SVG per picture, a mask per layer, and the
//! picture the model is sent, all on the 16:9 paint canvas (point 4).
//!
//! Everything here works on text and bytes; the command in
//! `commands/art/scaffold.rs` reads and writes the files.

pub mod book;
pub mod compose;
pub mod layer;
pub mod page;
pub mod render;
pub mod split;

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::record::sha256_hex as sha256;
use crate::seat::Shape;

use self::book::Book;
use self::compose::{Parts, Text, View};
use self::layer::Layer;
use self::page::Page;
use self::render::Renderer;

/// Above this share of changed pixels the layered file no longer draws what
/// the kit drew, usually because something in front was tagged into a
/// layer that stacks behind.
pub const DRIFT_LIMIT: f64 = 0.002;
/// Height of the small render used for the drift check.
const DRIFT_HEIGHT: u32 = 360;

/// One spread's or cover's scaffold, ready to write.
#[derive(Debug)]
pub struct PageScaffold {
    pub page: Page,
    /// The layered SVG (every layer, the sides and the hidden guides).
    pub svg: String,
    /// The picture the model is sent: painted layers on white.
    pub paint: Vec<u8>,
    /// Each layer's mask as PNG, bottom first.
    pub masks: Vec<(Layer, Vec<u8>, f64)>,
    /// Share of pixels where the layered file differs from the kit's.
    pub drift: f64,
    /// Characters the staging note names with no layer here. A cover has no
    /// note, so no one is missed there.
    pub missing: Vec<String>,
    /// The rest of the cast with no layer: the note doesn't name them.
    pub absent: Vec<String>,
    /// Figure layers that name no one in the book's cast.
    pub unknown: Vec<String>,
}

/// Build a spread's or cover's scaffold from the kit's SVG.
///
/// # Errors
///
/// When the SVG can't be split or rendered.
pub fn scaffold_page(
    book: &Book,
    page: Page,
    text: Text<'_>,
    kit_svg: &str,
    shape: Shape,
    renderer: &Renderer,
) -> Result<PageScaffold> {
    let split = split::split(kit_svg)?;
    let expected = match &text {
        Text::Verse(spread) => book.expected(spread),
        Text::Cover { .. } => Vec::new(),
    };
    let parts = Parts {
        split: &split,
        text,
    };
    let paint = render::png(&renderer.render(
        &parts.svg(&View::Paint),
        shape.width,
        shape.height,
        Some(render::WHITE),
    )?)?;
    let mut masks = Vec::new();
    for layer in parts.layers() {
        let pixmap = renderer.render(
            &parts.svg(&View::Only(layer.clone())),
            shape.width,
            shape.height,
            None,
        )?;
        let (png, cover) = render::mask(&pixmap)?;
        masks.push((layer, png, cover));
    }
    let v = split.view;
    let drift_w = drift_width(v.w, v.h);
    let kit = renderer.render(kit_svg, drift_w, DRIFT_HEIGHT, Some(render::WHITE))?;
    let ours = renderer.render(
        &parts.svg(&View::Source),
        drift_w,
        DRIFT_HEIGHT,
        Some(render::WHITE),
    )?;
    let figures: Vec<String> = parts
        .layers()
        .into_iter()
        .filter_map(|l| match l {
            Layer::Figure(who) => Some(who),
            _ => None,
        })
        .collect();
    let cast = book.figures();
    let (missing, absent) = cast
        .iter()
        .filter(|c| !figures.contains(c))
        .cloned()
        .partition(|c| expected.contains(c));
    Ok(PageScaffold {
        page,
        svg: parts.svg(&View::All),
        paint,
        masks,
        drift: render::drift(&kit, &ours),
        missing,
        absent,
        unknown: figures
            .iter()
            .filter(|f| !cast.contains(f))
            .cloned()
            .collect(),
    })
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a small positive picture width"
)]
fn drift_width(w: f64, h: f64) -> u32 {
    (f64::from(DRIFT_HEIGHT) * w / h).round().max(1.0) as u32
}

/// The paint size for a picture `height` pixels tall: 16:9.
#[must_use]
pub fn paint_shape(height: u32) -> Shape {
    let (a, b) = compose::PAINT_ASPECT;
    Shape {
        width: (height * a).div_ceil(b),
        height,
    }
}

/// The scaffold manifest, `scaffold.toml`, one per book: every picture's
/// files, their hashes, each mask's coverage and what to look at.
#[derive(Debug, Serialize, Deserialize)]
pub struct Manifest {
    pub book: String,
    pub shape: Shape,
    #[serde(rename = "page")]
    pub pages: Vec<PageEntry>,
}

/// One spread or cover in the manifest.
#[derive(Debug, Serialize, Deserialize)]
pub struct PageEntry {
    pub page: Page,
    pub svg: String,
    pub paint: String,
    pub paint_sha256: String,
    /// Share of pixels where the layered file differs from the kit's.
    pub drift: f64,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub missing_figures: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub absent_figures: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub unknown_figures: Vec<String>,
    #[serde(rename = "layer")]
    pub layers: Vec<LayerEntry>,
}

/// One layer's mask in the manifest.
#[derive(Debug, Serialize, Deserialize)]
pub struct LayerEntry {
    pub name: String,
    pub painted: bool,
    pub mask: String,
    pub mask_sha256: String,
    /// Share of the canvas the layer covers.
    pub coverage: f64,
}

impl PageScaffold {
    /// The file stem, `spread-02` or `cover-front`.
    #[must_use]
    pub fn stem(&self) -> String {
        self.page.to_string()
    }

    /// A mask's file name, relative to the book's folder.
    #[must_use]
    pub fn mask_path(&self, layer: &Layer) -> String {
        format!("masks/{}-{}.png", self.stem(), layer.name())
    }

    /// This picture's manifest entry.
    #[must_use]
    pub fn entry(&self) -> PageEntry {
        PageEntry {
            page: self.page,
            svg: format!("{}.svg", self.stem()),
            paint: format!("{}.png", self.stem()),
            paint_sha256: sha256(&self.paint),
            drift: round(self.drift),
            missing_figures: self.missing.clone(),
            absent_figures: self.absent.clone(),
            unknown_figures: self.unknown.clone(),
            layers: self
                .masks
                .iter()
                .map(|(layer, png, cover)| LayerEntry {
                    name: layer.to_string(),
                    painted: layer.painted(),
                    mask: self.mask_path(layer),
                    mask_sha256: sha256(png),
                    coverage: round(*cover),
                })
                .collect(),
        }
    }
}

fn round(x: f64) -> f64 {
    (x * 10_000.0).round() / 10_000.0
}
