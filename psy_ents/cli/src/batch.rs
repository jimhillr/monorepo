//! The batch step (`psy_ents` decision 0002 point 1): what goes in each item
//! of a flow, the words to paste, and the one page Jim follows. Everything
//! here works on values; `commands/art/batch.rs` reads and writes the
//! files.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use image::{GrayImage, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};

use crate::key::KEY;
use crate::person_seat::App;
use crate::scaffold::book::slug;
use crate::scaffold::page::Page;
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
    /// Its part of the one prompt that asks for the whole batch at once;
    /// only the whole and cast flows have one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<Part>,
}

/// What the one prompt says about one page or character sheet.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    /// Whose sheets go with it, as in file names (`miss-willow`).
    pub characters: Vec<String>,
    /// Sentences that are about this page or character alone.
    pub own: Vec<String>,
}

/// The name a character's sheet is uploaded under, so the one prompt can
/// call for it.
#[must_use]
pub fn sheet_name(character: &str) -> String {
    format!("character-{character}")
}

/// Everyone in the batch's parts, each once, in the order they come up.
#[must_use]
pub fn everyone(items: &[BatchItem]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for who in items
        .iter()
        .filter_map(|i| i.part.as_ref())
        .flat_map(|p| &p.characters)
    {
        if !out.contains(who) {
            out.push(who.clone());
        }
    }
    out.sort();
    out
}

/// What names start with when several books go up together: `book-05-`.
#[must_use]
pub fn book_prefix(book: &str) -> String {
    format!("{BOOK}{}-", book.split('-').next().unwrap_or_default())
}

/// The book's number in a name such as `book-05-cast-dad`, and the rest.
#[must_use]
pub fn of_book(id: &str) -> (Option<&str>, &str) {
    id.strip_prefix(BOOK)
        .and_then(|r| r.split_once('-'))
        .filter(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        .map_or((None, id), |(n, rest)| (Some(n), rest))
}

/// How many books the items come from.
fn books(items: &[BatchItem]) -> usize {
    items
        .iter()
        .map(|i| of_book(&i.id).0)
        .collect::<BTreeSet<_>>()
        .len()
}

/// The most pictures Flow paints in one go (Jim, 2026-12-25).
pub const MOST_AT_ONCE: usize = 24;

/// How many pictures to ask for in each go: as few goes as possible, all the
/// same size or one apart. 56 pictures are 19, 19 and 18.
#[must_use]
pub fn goes(count: usize) -> Vec<usize> {
    let n = count.div_ceil(MOST_AT_ONCE);
    (0..n)
        .map(|i| count / n + usize::from(i < count % n))
        .collect()
}

/// The list of pictures and how to work through it, cut into goes when it is
/// longer than Flow paints at once.
fn in_goes(entries: &[String]) -> String {
    let count = entries.len();
    let sizes = goes(count);
    if sizes.len() < 2 {
        return format!(
            "The images:{}\n\n\
             If you can't make all {count} in one go, make as many as you can in this order, then tell me which are left.",
            entries.concat()
        );
    }
    let all = sizes.len();
    let mut out = format!(
        "Work in {all} batches, because at most {MOST_AT_ONCE} images can be made at a time. Start batch 1 now. When every image of a batch is finished, make any that failed again, then go straight on to the next batch."
    );
    let mut from = 0;
    for (i, size) in sizes.iter().enumerate() {
        let to = from + size;
        let _ = write!(
            out,
            "\n\nBatch {} of {all}, images {} to {to}:{}",
            i + 1,
            from + 1,
            entries[from..to].concat()
        );
        from = to;
    }
    let _ = write!(
        out,
        "\n\nIf you have to stop between batches, tell me which batch is next, and I will say \"continue\"."
    );
    out
}

/// One prompt for the whole batch, for an app that works through many
/// pictures by itself (Flow's Agent). It calls each picture by the name it
/// was uploaded under, and `keys` pictures say which is which. `None` when
/// an item has no part in it.
#[must_use]
pub fn prompt_for_all(items: &[BatchItem], keys: usize) -> Option<String> {
    if of_book(&items.first()?.id).1.starts_with(CAST) {
        return cast_for_all(items, keys);
    }
    let mut entries = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let mut list = String::new();
        let part = item.part.as_ref()?;
        let (book, id) = of_book(&item.id);
        let page: Page = id.parse().ok()?;
        let book = book.map_or_else(String::new, |n| {
            format!(" of book {}", n.trim_start_matches('0'))
        });
        let _ = write!(list, "\n{}. {} ({}{book}).", i + 1, item.id, page.title());
        if part.characters.is_empty() {
            list.push_str(" No characters.");
        } else {
            let sheets: Vec<String> = part.characters.iter().map(|c| sheet_name(c)).collect();
            let _ = write!(list, " Characters: {}.", sheets.join(", "));
        }
        for say in &part.own {
            let _ = write!(list, " {say}");
        }
        entries.push(list);
    }
    let list = in_goes(&entries);
    let first = &items.first()?.id;
    let count = items.len();
    let names = names(keys);
    let sheets = everyone(items).len();
    let from = match books(items) {
        1 => "one children's picture book".to_owned(),
        n => format!("{n} children's picture books in one series"),
    };
    Some(format!(
        "This project has {count} drawings of the pages of {from} and {sheets} character sheets. I call each by its name.\n\n\
         {names}\n\n\
         Make {count} new images, one from each drawing in the list below, in the wide 16:9 shape. Each is a separate image: never put two drawings in one. For each, edit the drawing I name, and attach only the character sheets I name beside it as references. Name each new image after its drawing with -painted added, such as {first}-painted.\n\n\
         Every new image is a fresh painting: a copy of a drawing doesn't count. When one is finished, compare it with its own drawing. It has the same people and things in it, nobody extra, and nothing from another page. If not, make it again.\n\n\
         For every image: repaint the drawing as a page of {STYLE}. {LIVELY} Draw only the characters named for it, each exactly as on their sheet, once. {LOOSE} {ROOM} Add no arrows or marks that aren't in the drawing. {NO_WORDS}\n\n\
         {list}"
    ))
}

/// Flow's Agent sees IDs, not file names, so the keys say which is which.
fn names(keys: usize) -> String {
    let (keys, the_key) = if keys > 1 {
        (
            format!("The {keys} called {KEY}-1 to {KEY}-{keys} show the rest small"),
            "a key",
        )
    } else {
        (
            format!("The one called {KEY} shows them all small"),
            "the key",
        )
    };
    format!(
        "You may see only an ID for each picture, not its name. {keys}, each with its name under it. First look at every picture, find it on {the_key}, and rename it in the project to that name. Then list the names with their IDs and go straight on. Never paint {the_key} or use it as a reference."
    )
}

/// The one prompt for a batch of character sheets.
fn cast_for_all(items: &[BatchItem], keys: usize) -> Option<String> {
    let mut entries = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let mut list = String::new();
        let part = item.part.as_ref()?;
        let name = title_name(of_book(&item.id).1.strip_prefix(CAST)?);
        let _ = write!(list, "\n{}. {}: {name}.", i + 1, item.id);
        for say in &part.own {
            let _ = write!(list, " {say}");
        }
        entries.push(list);
    }
    let list = in_goes(&entries);
    let first = &items.first()?.id;
    let count = items.len();
    let names = names(keys);
    let from = if books(items) > 1 {
        "book series. Two characters with the same name in different books are different people"
    } else {
        "book"
    };
    Some(format!(
        "This project has {count} drawings, each of one character from the same children's picture {from}. I call each by its name.\n\n\
         {names}\n\n\
         Make {count} new images, one from each drawing in the list below, in the wide 16:9 shape. Each is a separate image: never put two characters in one. Name each new image after its drawing with -painted added, such as {first}-painted.\n\n\
         For every image: make a character sheet of the one character in the drawing I name, for {STYLE}: {SHEET} All {count} sheets are painted the same way, as if by one artist. {NO_WORDS}\n\n\
         {list}"
    ))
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
    Page::Spread(number).to_string()
}

/// A cast sheet's item id, `cast-miss-willow`.
#[must_use]
pub fn cast_id(figure: &str) -> String {
    format!("{CAST}{figure}")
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
/// (decision 0002 point 2). Arrows, powers, eggs and words are never painted.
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

const KEEP: &str = "Keep every shape where it is: the same poses, places and sizes.";
/// For the painted pages. The drawings are stiff, and the model kept them so:
/// "robotic" arms and legs (Jim, 2026-12-24).
const LIVELY: &str = "Keep the layout: everyone and everything in the same place, at the same size, turned the same way and doing the same thing. But the drawing is only a stiff layout, so draw the people the way real people move: soft elbows and knees, loose shoulders and hands, weight on one leg, and no two arms or legs alike.";
/// Where the words go. A cover shows no wash: it came back as a pale box.
const ROOM: &str = "Keep the pale wash area soft and quiet with no detail, because the words go there later. A front cover has no wash: keep its top third just as open and calm as in the drawing, with no box or panel, because the title goes there later.";
const LOOSE: &str = "Leave out the things that float around or are held on the sheets: everyone wears and holds only what the drawing shows.";
/// For a page with a science inset.
pub const INSET: &str = "Keep the science inset (the round lens or the side panel) and everything in it exactly where it is, arrows too.";

/// What the words to paste say. They ask for what the pilot showed works
/// (pilot C: keep the layout, use the cast sheets, no painted words) and
/// never try to talk past a safety filter (decision 0002, Downsides).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ask {
    /// Which picture of the book; `None` for a cast sheet.
    pub page: Option<Page>,
    /// The characters in the picture, by name.
    pub who: Vec<String>,
    /// Whose cast sheets are attached, in the order they stand on the one
    /// picture that holds them.
    pub sheets: Vec<String>,
    /// What to watch for with the characters in the picture, a sentence
    /// each, such as something a sheet got wrong.
    pub notes: Vec<String>,
    /// Whether the picture has a science inset, such as a lens.
    pub inset: bool,
    /// For a cast sheet: the character's name and note.
    pub character: Option<(String, String)>,
}

const STYLE: &str = "a soft watercolor children's picture book";
/// What every cast sheet's id starts with.
const CAST: &str = "cast-";
/// What a name starts with when several books go up together.
const BOOK: &str = "book-";
/// What a character sheet shows and how it is painted.
const SHEET: &str = "a front view, a side view and three poses, on plain white. Keep the drawing's shape and colors but not how it is drawn: paint with soft watercolor washes, fine brown outlines and gentle shading, no flat color and no thick gray outline.";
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
    let mut sheets = String::new();
    if !ask.sheets.is_empty() {
        let _ = write!(
            sheets,
            " The second picture is their character sheets, in rows from the top left: {}. Draw each character exactly as on it, once. {LOOSE}",
            ask.sheets.join(", ")
        );
    }
    for note in &ask.notes {
        let _ = write!(sheets, " {note}");
    }
    // With sheets beside it, say which picture is the page.
    let page = if ask.sheets.is_empty() {
        "attached picture"
    } else {
        "first attached picture"
    };
    let part = ask.page.unwrap_or(Page::Spread(1)).title();
    let keep = KEEP;
    let inset = if ask.inset {
        &format!("{INSET} Add no other arrows or marks.")
    } else {
        "Add no arrows or marks."
    };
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
                "Make a character sheet for {name}{note}, for {STYLE}: a front view, a side view and three poses, on plain white. If a drawing is attached, keep its shape and colors but not how it is drawn: paint with soft watercolor washes, fine brown outlines and gentle shading, no flat color and no thick gray outline.{sheets} {NO_WORDS}"
            )
        }
        Flow::Whole => write!(
            p,
            "Repaint the {page} as {part} of {STYLE}. {LIVELY}{who}{sheets} {inset} {ROOM} {NO_WORDS}"
        ),
        Flow::Scene => write!(
            p,
            "Repaint the attached background as {part} of {STYLE}, with no characters in it. {keep} Keep the pale wash area soft and quiet with no detail. {NO_WORDS}"
        ),
        Flow::Figures => write!(
            p,
            "Repaint only the characters in the {page}, in the style of {STYLE}, on plain white. {keep}{who}{sheets} {NO_WORDS}"
        ),
        Flow::Diagram => write!(
            p,
            "Repaint the attached science picture in the style of {STYLE}, on plain white. {keep} Keep every arrow and line where it is. {NO_WORDS}"
        ),
        Flow::Clean => write!(
            p,
            "Clean up the {page}, {part} of {STYLE}: smooth the seams, soften harsh lines and fix small mistakes. Change nothing else: keep every character, pose, color and place.{who}{sheets} {NO_WORDS}"
        ),
    };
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
            sheets: vec!["Pip".into(), "Miss Willow".into()],
            notes: Vec::new(),
            inset: false,
            character: None,
            page: Some(Page::Spread(2)),
        };
        let whole = prompt(Flow::Whole, &ask);
        assert!(
            whole.starts_with("Repaint the first attached picture"),
            "{whole}"
        );
        assert!(
            whole.contains("in the same place, at the same size") && whole.contains("soft elbows"),
            "{whole}"
        );
        assert!(whole.contains("Pip, Miss Willow"), "{whole}");
        assert!(whole.contains("character sheets"), "{whole}");
        assert!(whole.contains("as one spread of"), "{whole}");
        assert!(whole.contains("Add no arrows"), "{whole}");
        let lens = prompt(
            Flow::Whole,
            &Ask {
                inset: true,
                ..ask.clone()
            },
        );
        assert!(lens.contains("the science inset"), "{lens}");
        let cover = prompt(
            Flow::Whole,
            &Ask {
                page: Some(Page::Front),
                ..ask.clone()
            },
        );
        assert!(cover.contains("as the front cover of"), "{cover}");
        let cast = prompt(
            Flow::Cast,
            &Ask {
                character: Some(("Pip".into(), "can shrink".into())),
                ..Ask::default()
            },
        );
        assert!(cast.contains("Pip (can shrink)"), "{cast}");
        assert!(
            cast.contains("no flat color"),
            "the people came back flat: {cast}"
        );
        let noted = Ask {
            notes: vec!["Ben's helmet has no brim.".into()],
            ..ask.clone()
        };
        assert!(prompt(Flow::Whole, &noted).contains(" Ben's helmet has no brim. "));
        for flow in Flow::ALL {
            let p = prompt(flow, &ask);
            assert!(p.contains(NO_WORDS), "{flow}: {p}");
            assert!(!p.contains('\n'), "{flow}: one line to paste");
        }
        assert!(!prompt(Flow::Scene, &Ask::default()).contains("In this picture"));
    }

    #[test]
    fn one_prompt_calls_every_picture_by_its_file_name() {
        let item = |id: &str, part| BatchItem {
            order: 1,
            id: id.into(),
            folder: String::new(),
            upload: true,
            references: Vec::new(),
            prompt: String::new(),
            eggs: false,
            part,
        };
        let part = |who: &[&str], own: &[&str]| {
            Some(Part {
                characters: who.iter().map(|w| (*w).to_owned()).collect(),
                own: own.iter().map(|w| (*w).to_owned()).collect(),
            })
        };
        let mut items = vec![
            item("spread-02", part(&["miss-willow", "ben"], &[INSET])),
            item("cover-back", part(&["ben"], &["Ben's helmet has no brim."])),
        ];
        let all = prompt_for_all(&items, 1).unwrap_or_default();
        assert!(
            all.contains("2 drawings") && all.contains("2 character sheets"),
            "{all}"
        );
        assert!(all.contains("The one called key"), "{all}");
        assert!(all.contains("such as spread-02-painted"), "{all}");
        assert!(
            all.contains("1. spread-02 (one spread). Characters: character-miss-willow, character-ben. Keep the science inset"),
            "{all}"
        );
        assert!(
            all.contains("2. cover-back (the back cover). Characters: character-ben. Ben's helmet has no brim."),
            "{all}"
        );
        let sheet = |id: &str, own: &[&str]| {
            let own = own.iter().map(|s| (*s).to_owned()).collect();
            item(
                id,
                Some(Part {
                    characters: Vec::new(),
                    own,
                }),
            )
        };
        let cast = [
            sheet("cast-pip", &[]),
            sheet("cast-miss-willow", &["She wears round glasses."]),
        ];
        let all = prompt_for_all(&cast, 1).unwrap_or_default();
        assert!(all.contains("The one called key"), "{all}");
        assert!(all.contains("such as cast-pip-painted"), "{all}");
        assert!(
            all.contains("2. cast-miss-willow: Miss Willow. She wears round glasses."),
            "{all}"
        );
        let two = [
            sheet("book-05-cast-dad", &[]),
            sheet("book-08-cast-dad", &[]),
        ];
        let all = prompt_for_all(&two, 4).unwrap_or_default();
        assert!(all.contains("The 4 called key-1 to key-4 show"), "{all}");
        assert!(all.contains("are different people"), "{all}");
        assert!(all.contains("2. book-08-cast-dad: Dad."), "{all}");
        let two = [
            item("book-03-spread-02", part(&["moss"], &[])),
            item("book-04-cover-front", part(&["book-04-dad"], &[])),
        ];
        let all = prompt_for_all(&two, 1).unwrap_or_default();
        assert!(all.contains("pages of 2 children's picture books"), "{all}");
        assert!(
            all.contains(
                "1. book-03-spread-02 (one spread of book 3). Characters: character-moss."
            ),
            "{all}"
        );
        assert!(all.contains("character-book-04-dad."), "{all}");
        items.push(item("cast-pip", None));
        assert_eq!(prompt_for_all(&items, 1), None);
    }

    #[test]
    fn goes_are_equal_and_never_more_than_flow_paints() {
        assert_eq!(goes(12), [12]);
        assert_eq!(goes(24), [24]);
        assert_eq!(goes(25), [13, 12]);
        assert_eq!(goes(56), [19, 19, 18]);
        for count in 1..200 {
            let sizes = goes(count);
            assert_eq!(sizes.iter().sum::<usize>(), count);
            assert!(sizes.iter().all(|s| *s <= MOST_AT_ONCE));
            assert!(sizes[0] - sizes[sizes.len() - 1] <= 1);
        }
    }

    #[test]
    fn a_long_list_is_cut_into_goes() {
        let entries: Vec<String> = (1..=56).map(|i| format!("\n{i}. x")).collect();
        let text = in_goes(&entries);
        assert!(text.contains("Work in 3 batches"));
        assert!(text.contains("Batch 2 of 3, images 20 to 38:\n20. x"));
        assert!(text.contains("Batch 3 of 3, images 39 to 56:\n39. x"));
        assert!(in_goes(&entries[..12]).starts_with("The images:\n1. x"));
    }
}
