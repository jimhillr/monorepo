//! The batch step (`psy_ents` decision 0002 point 1): what goes in each item
//! of a flow, the words to paste, and the one page Jim follows. Everything
//! here works on values; `commands/art/batch.rs` reads and writes the
//! files.

use std::fmt::Write as _;

use image::{GrayImage, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};

use crate::person_seat::App;
use crate::scaffold::book::slug;
use crate::seat::{Flow, Shape};

/// The batch's own record, `batch.toml` in the batch folder: what each
/// numbered folder holds, so ingest can match pictures back to items.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BatchFile {
    pub book: String,
    pub title: String,
    pub date: String,
    pub flow: Flow,
    pub app: App,
    pub shape: Shape,
    /// Counts from 1; later rounds hold what failed or came up since.
    #[serde(default = "first")]
    pub round: u32,
    #[serde(default, rename = "item")]
    pub items: Vec<BatchItem>,
}

const fn first() -> u32 {
    1
}

/// One numbered folder of a batch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchItem {
    /// Counts from 1, the order Jim runs them in.
    pub order: usize,
    pub id: String,
    /// The folder, relative to the batch folder (`01-spread-02`).
    pub folder: String,
    /// Whether the folder has a picture to upload; a cast sheet may start
    /// from the prompt alone.
    pub upload: bool,
    /// Reference file names inside the folder, in upload order.
    #[serde(default)]
    pub references: Vec<String>,
    pub prompt: String,
    /// Whether the upload has the eggs on it (a stitched spread), so the
    /// check step looks for them in what comes back.
    #[serde(default)]
    pub eggs: bool,
}

/// The batch folder's name: `<date>-<book>-<flow>`, then `-2`, `-3` for
/// later rounds.
#[must_use]
pub fn dir_name(date: &str, book: &str, flow: Flow, round: u32) -> String {
    if round <= 1 {
        format!("{date}-{book}-{flow}")
    } else {
        format!("{date}-{book}-{flow}-{round}")
    }
}

/// A spread's item id, `spread-02`, the same stem the scaffold uses.
#[must_use]
pub fn spread_id(number: usize) -> String {
    format!("spread-{number:02}")
}

/// A cast sheet's item id, `cast-miss-willow`.
#[must_use]
pub fn cast_id(figure: &str) -> String {
    format!("cast-{figure}")
}

/// A character's name from its layer slug: `miss-willow` is `Miss Willow`.
#[must_use]
pub fn title_name(figure: &str) -> String {
    figure
        .split('-')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next().map_or_else(String::new, |f| {
                f.to_uppercase().chain(c).collect::<String>()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Each character in a list such as `Pip (can shrink), with Miss Willow
/// (can peek through time)` with its note: `(pip, Pip, can shrink)`.
#[must_use]
pub fn described(list: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    let mut name = String::new();
    let mut note = String::new();
    let mut depth = 0_u32;
    let mut push = |name: &mut String, note: &mut String| {
        let n = name
            .trim()
            .trim_start_matches("and ")
            .trim_start_matches("with ")
            .trim()
            .to_owned();
        if !n.is_empty() {
            out.push((n, note.trim().to_owned()));
        }
        name.clear();
        note.clear();
    };
    for c in list.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => push(&mut name, &mut note),
            _ if depth == 0 => {
                name.push(c);
                if let Some(before) = name.strip_suffix(" and ") {
                    let mut before = before.to_owned();
                    push(&mut before, &mut note);
                    name.clear();
                }
            }
            _ => note.push(c),
        }
    }
    push(&mut name, &mut note);
    let (entries, notes): (Vec<String>, Vec<String>) = out.into_iter().unzip();
    crate::scaffold::book::called(&entries)
        .into_iter()
        .zip(notes)
        .filter_map(|(name, note)| name.map(|n| (slug(&n), n, note)))
        .collect()
}

/// Whether a layer is part of the upload for a flow. Whole and clean send
/// the whole picture; the Pieces flows send only their own layers
/// (decision 0002 point 2). Powers, eggs and words are never painted.
#[must_use]
pub fn keeps(flow: Flow, layer: &str) -> bool {
    match flow {
        Flow::Scene => matches!(layer, "scene" | "front" | "calm"),
        Flow::Figures => layer.starts_with("figure:"),
        Flow::Diagram => layer == "diagram",
        Flow::Cast | Flow::Whole | Flow::Clean => true,
    }
}

/// The paint picture with everything outside `masks` turned to white
/// paper: the upload for a Pieces flow or a cast sheet's pose.
#[must_use]
pub fn masked(paint: &RgbaImage, masks: &[GrayImage]) -> RgbaImage {
    let mut out = paint.clone();
    for (x, y, px) in out.enumerate_pixels_mut() {
        let set = masks
            .iter()
            .any(|m| m.get_pixel_checked(x, y).is_some_and(|p| p.0[0] > 127));
        if !set {
            *px = Rgba([255, 255, 255, 255]);
        }
    }
    out
}

/// What the words to paste say. They ask for what the pilot showed works
/// (pilot C: keep the layout, use the cast sheets, no painted words) and
/// never try to talk past a safety filter (decision 0002, Downsides).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ask {
    /// The characters in the picture, by name.
    pub who: Vec<String>,
    /// Whether cast sheets are attached.
    pub sheets: bool,
    /// For a cast sheet: the character's name and note.
    pub character: Option<(String, String)>,
}

const STYLE: &str = "a soft watercolor children's picture book";
const NO_WORDS: &str = "Paint no letters, words or labels anywhere.";

/// The prompt for one item of `flow`.
#[must_use]
pub fn prompt(flow: Flow, ask: &Ask) -> String {
    let mut p = String::new();
    let who = if ask.who.is_empty() {
        String::new()
    } else {
        format!(" In this picture: {}.", ask.who.join(", "))
    };
    let sheets = if ask.sheets {
        " Draw each character exactly as on the attached character sheets."
    } else {
        ""
    };
    let keep = "Keep every shape where it is: the same poses, places and sizes.";
    let _ = match flow {
        Flow::Cast => {
            let (name, note) = ask.character.clone().unwrap_or_default();
            let note = if note.is_empty() {
                String::new()
            } else {
                format!(" ({note})")
            };
            write!(
                p,
                "Make a character sheet for {name}{note}, for {STYLE}: a front view, a side view and three poses, on plain white. If a drawing is attached, keep its shape and colors. {NO_WORDS}"
            )
        }
        Flow::Whole => write!(
            p,
            "Repaint the attached picture as one spread of {STYLE}. {keep}{who}{sheets} Remove every arrow and guide mark. Keep the pale wash area soft and quiet with no detail, because the words go there later. {NO_WORDS}"
        ),
        Flow::Scene => write!(
            p,
            "Repaint the attached background as one spread of {STYLE}, with no characters in it. {keep} Keep the pale wash area soft and quiet with no detail. {NO_WORDS}"
        ),
        Flow::Figures => write!(
            p,
            "Repaint only the characters in the attached picture, in the style of {STYLE}, on plain white. {keep}{who}{sheets} {NO_WORDS}"
        ),
        Flow::Diagram => write!(
            p,
            "Repaint the attached science picture in the style of {STYLE}, on plain white. {keep} Keep every arrow and line where it is. {NO_WORDS}"
        ),
        Flow::Clean => write!(
            p,
            "Clean up the attached picture-book spread: smooth the seams, soften harsh lines and fix small mistakes. Change nothing else: keep every character, pose, color and place.{who}{sheets} {NO_WORDS}"
        ),
    };
    p
}

/// The one page Jim follows for a batch, `batch.md`.
#[must_use]
pub fn page(batch: &BatchFile) -> String {
    let mut p = String::new();
    let n = batch.items.len();
    let uploads = if n == 1 { "item" } else { "items" };
    let _ = writeln!(
        p,
        "# {}: {} batch, {}{}\n\nRun these {n} {uploads} in {}, in order. For each one: open its folder, upload every picture in it ({} first, then the `ref-` pictures), paste the prompt below (the same words are in its `prompt.txt`), and generate. Download every picture you like into one folder; names and order don't matter.\n\nThen run:\n\n```sh\npsy-ents art ingest --batch <this folder> --runs <the same runs folder> <the downloads folder>\n```\n",
        batch.title,
        batch.flow,
        batch.date,
        if batch.round > 1 {
            format!(", round {}", batch.round)
        } else {
            String::new()
        },
        batch.app.title(),
        crate::person_seat::UPLOAD,
    );
    for item in &batch.items {
        let mut files: Vec<String> = Vec::new();
        if item.upload {
            files.push(crate::person_seat::UPLOAD.to_owned());
        }
        files.extend(item.references.iter().cloned());
        let files = if files.is_empty() {
            "nothing to upload".to_owned()
        } else {
            files
                .iter()
                .map(|f| format!("`{f}`"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let _ = writeln!(
            p,
            "## {}. {}\n\nFolder `{}/`: {files}\n\n```text\n{}\n```\n",
            item.order, item.id, item.folder, item.prompt
        );
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Luma;

    #[test]
    fn names_and_notes_from_the_cast_line() {
        let got = described(
            "Pip (can shrink), Fern (talks to plants, and trees), with Miss Willow (can peek through time)",
        );
        assert_eq!(
            got,
            vec![
                ("pip".into(), "Pip".into(), "can shrink".into()),
                (
                    "fern".into(),
                    "Fern".into(),
                    "talks to plants, and trees".into()
                ),
                (
                    "miss-willow".into(),
                    "Miss Willow".into(),
                    "can peek through time".into()
                ),
            ]
        );
        let family = described("Rose (a child) and her grandfather, Pop");
        assert_eq!(family.len(), 2);
        assert_eq!(family[1].0, "pop");
        let people = described("Kate (a child who climbs) and Ben (the grown-up)");
        assert_eq!(people[1].0, "ben");
        assert_eq!(title_name("miss-willow"), "Miss Willow");
    }

    #[test]
    fn pieces_flows_keep_only_their_layers() {
        assert!(keeps(Flow::Scene, "scene") && keeps(Flow::Scene, "calm"));
        assert!(!keeps(Flow::Scene, "figure:pip"));
        assert!(keeps(Flow::Figures, "figure:pip") && !keeps(Flow::Figures, "front"));
        assert!(keeps(Flow::Diagram, "diagram") && !keeps(Flow::Diagram, "scene"));
        assert!(keeps(Flow::Whole, "figure:pip"));
    }

    #[test]
    fn masked_turns_the_rest_to_paper() {
        let paint = RgbaImage::from_pixel(4, 2, Rgba([10, 20, 30, 255]));
        let mut mask = GrayImage::new(4, 2);
        mask.put_pixel(1, 1, Luma([255]));
        let out = masked(&paint, &[mask]);
        assert_eq!(out.get_pixel(1, 1).0, [10, 20, 30, 255]);
        assert_eq!(out.get_pixel(0, 0).0, [255, 255, 255, 255]);
    }

    #[test]
    fn prompts_keep_the_layout_and_never_ask_for_words() {
        let ask = Ask {
            who: vec!["Pip".into(), "Miss Willow".into()],
            sheets: true,
            character: None,
        };
        let whole = prompt(Flow::Whole, &ask);
        assert!(whole.contains("same poses, places and sizes"), "{whole}");
        assert!(whole.contains("Pip, Miss Willow"), "{whole}");
        assert!(whole.contains("character sheets"), "{whole}");
        let cast = prompt(
            Flow::Cast,
            &Ask {
                character: Some(("Pip".into(), "can shrink".into())),
                ..Ask::default()
            },
        );
        assert!(cast.contains("Pip (can shrink)"), "{cast}");
        for flow in Flow::ALL {
            let p = prompt(flow, &ask);
            assert!(p.contains(NO_WORDS), "{flow}: {p}");
            assert!(!p.contains('\n'), "{flow}: one line to paste");
        }
        assert!(!prompt(Flow::Scene, &Ask::default()).contains("In this picture"));
    }

    #[test]
    fn page_lists_items_in_order_with_their_prompts() {
        let batch = BatchFile {
            book: "01-go-climbing".into(),
            title: "Go Climbing".into(),
            date: "2026-12-23".into(),
            flow: Flow::Whole,
            app: App::Flow,
            shape: Shape::PAINT,
            round: 1,
            items: vec![
                BatchItem {
                    order: 1,
                    id: "spread-02".into(),
                    folder: "01-spread-02".into(),
                    upload: true,
                    references: vec!["ref-1-pip.png".into()],
                    prompt: "Repaint A.".into(),
                    eggs: false,
                },
                BatchItem {
                    order: 2,
                    id: "spread-03".into(),
                    folder: "02-spread-03".into(),
                    upload: true,
                    references: vec![],
                    prompt: "Repaint B.".into(),
                    eggs: false,
                },
            ],
        };
        let page = page(&batch);
        assert!(page.starts_with("# Go Climbing: whole batch, 2026-12-23"));
        assert!(page.contains("Flow (Nano Banana)"));
        let a = page.find("## 1. spread-02").unwrap_or(usize::MAX);
        let b = page.find("## 2. spread-03").unwrap_or(0);
        assert!(a < b, "{page}");
        assert!(page.contains("`upload.png`, `ref-1-pip.png`"));
        assert!(page.contains("```text\nRepaint A.\n```"));
    }
}
