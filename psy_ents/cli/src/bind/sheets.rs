//! What goes on each sheet of the three PDFs, the version 3 books' sizes
//! and order:
//!
//! - **Pages:** one page a sheet with bleed, for a printer.
//! - **Spreads:** two pages side by side, to read on a screen and review.
//! - **Booklet:** two pages on a side of letter paper, in the order that
//!   reads right once printed on both sides, folded and stapled.

use std::fmt::Write as _;

use super::layers::Overlay;
use super::lettering::{Style, text};
use super::verse::Verse;
use super::{BLEED, FOLD, PAGE, SPREAD_W, Side};
use crate::batch::spread_id;

/// A part of a page or sheet: x, y, width and height in hundredths of an
/// inch.
pub type Area = [f64; 4];

/// The front cover's picture.
pub const FRONT: &str = "front";
/// The back cover's picture.
pub const BACK: &str = "back";

const LETTER: (f64, f64) = (1100.0, 850.0);
/// A booklet page's side: 5.25 inches.
const SMALL: f64 = 525.0;
const SMALL_TOP: f64 = 150.0;

/// One spread of the story over its picture, named by [`spread_id`].
#[derive(Clone, Debug)]
pub struct Story {
    pub number: usize,
    pub over: Overlay,
    pub verse: Verse,
}

/// A book ready to lay on sheets. The covers' words and the two pages after
/// the story are markup in page units.
#[derive(Clone, Debug)]
pub struct Volume {
    pub title: String,
    pub front: String,
    pub story: Vec<Story>,
    pub meet: String,
    pub more: String,
    pub back: String,
}

/// One page of the book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaf {
    Front,
    /// A page of the story: the spread's place in the book, and which page.
    Story(usize, Side),
    Meet,
    More,
    /// Fills a booklet up to whole sheets.
    Blank,
    Back,
}

/// A drawing laid on a sheet.
#[derive(Clone, Debug)]
pub struct Part {
    /// A whole SVG document; what is outside its view is cut off.
    pub svg: String,
    pub at: Area,
}

/// One side of a sheet.
#[derive(Clone, Debug)]
pub struct Sheet {
    pub width: f64,
    pub height: f64,
    /// How much a printer cuts off every side.
    pub trim: f64,
    pub parts: Vec<Part>,
}

/// An SVG document showing `view` of `body`.
pub(super) fn document(defs: &str, body: &str, view: Area) -> String {
    let [x, y, w, h] = view;
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" viewBox="{x} {y} {w} {h}" width="{w}" height="{h}">{defs}{body}</svg>"#
    )
}

fn picture(name: &str, width: f64) -> String {
    format!(r#"<image href="{name}" width="{width}" height="{PAGE}" preserveAspectRatio="none"/>"#)
}

impl Story {
    /// The spread, or the part `view` of it, with the words of one page or
    /// both.
    fn svg(&self, side: Option<Side>, view: Area) -> String {
        let body = [
            picture(&spread_id(self.number), SPREAD_W),
            self.over.body.clone(),
            self.verse.svg(side),
        ]
        .concat();
        document(&self.over.defs, &body, view)
    }
}

impl Volume {
    /// The book's pages in reading order.
    #[must_use]
    pub fn leaves(&self) -> Vec<Leaf> {
        let mut out = vec![Leaf::Front];
        for i in 0..self.story.len() {
            out.extend([Leaf::Story(i, Side::Left), Leaf::Story(i, Side::Right)]);
        }
        out.extend([Leaf::Meet, Leaf::More, Leaf::Back]);
        out
    }

    /// The part `view` of one page.
    fn leaf(&self, leaf: Leaf, view: Area) -> String {
        let cover = |name: &str, words: &str| {
            document("", &format!("{}{words}", picture(name, PAGE)), view)
        };
        match leaf {
            Leaf::Front => cover(FRONT, &self.front),
            Leaf::Back => cover(BACK, &self.back),
            Leaf::Meet => document("", &self.meet, view),
            Leaf::More => document("", &self.more, view),
            Leaf::Blank => document("", "", view),
            Leaf::Story(at, side) => {
                let [x, y, w, h] = view;
                self.story[at].svg(Some(side), [x + side.x(), y, w, h])
            }
        }
    }

    /// One page a sheet, with bleed.
    #[must_use]
    pub fn pages(&self) -> Vec<Sheet> {
        let whole = [0.0, 0.0, PAGE, PAGE];
        self.leaves()
            .into_iter()
            .map(|leaf| Sheet {
                width: PAGE,
                height: PAGE,
                trim: BLEED,
                parts: vec![Part {
                    svg: self.leaf(leaf, whole),
                    at: whole,
                }],
            })
            .collect()
    }

    /// Two pages side by side: the covers, the story, the last two pages.
    #[must_use]
    pub fn spreads(&self) -> Vec<Sheet> {
        let whole = [0.0, 0.0, SPREAD_W, PAGE];
        let pair = |left: Leaf, right: Leaf| {
            // Each page up to the fold, without the bleed that overlaps there.
            let width = PAGE - BLEED;
            vec![
                Part {
                    svg: self.leaf(left, [0.0, 0.0, width, PAGE]),
                    at: [0.0, 0.0, width, PAGE],
                },
                Part {
                    svg: self.leaf(right, [BLEED, 0.0, width, PAGE]),
                    at: [FOLD, 0.0, width, PAGE],
                },
            ]
        };
        let fold = Part {
            svg: document(
                "",
                &format!(
                    r##"<path d="M{FOLD} 0V{PAGE}" stroke="#fff" stroke-width="1.5" stroke-dasharray="6 6" opacity="0.8"/>"##
                ),
                whole,
            ),
            at: whole,
        };
        let story = self.story.iter().map(|s| {
            vec![Part {
                svg: s.svg(None, whole),
                at: whole,
            }]
        });
        std::iter::once(pair(Leaf::Back, Leaf::Front))
            .chain(story)
            .chain(std::iter::once(pair(Leaf::Meet, Leaf::More)))
            .map(|mut parts| {
                parts.push(fold.clone());
                Sheet {
                    width: SPREAD_W,
                    height: PAGE,
                    trim: 0.0,
                    parts,
                }
            })
            .collect()
    }

    /// The booklet's pages in reading order: a whole number of folded
    /// sheets, four pages each, with blanks before the back cover.
    fn folded(&self) -> Vec<Leaf> {
        let mut leaves = self.leaves();
        while !leaves.len().is_multiple_of(4) {
            leaves.insert(leaves.len() - 1, Leaf::Blank);
        }
        leaves
    }

    /// Letter paper, printed on both sides, folded and stapled.
    #[must_use]
    pub fn booklet(&self) -> Vec<Sheet> {
        let leaves = self.folded();
        let count = leaves.len();
        let mut out = Vec::new();
        for sheet in 0..count / 4 {
            let (first, last) = (2 * sheet, count - 1 - 2 * sheet);
            for (left, right, face) in [(last, first, "front"), (first + 1, last - 1, "back")] {
                let label = format!(
                    "{}  ·  sheet {} {face}  ·  print two-sided, flip on the short edge, fold and staple",
                    self.title,
                    sheet + 1
                );
                out.push(self.letter(&leaves, left, right, &label));
            }
        }
        out
    }

    fn letter(&self, leaves: &[Leaf], left: usize, right: usize, label: &str) -> Sheet {
        let (width, height) = LETTER;
        let middle = width / 2.0;
        let gray = |size| Style::new(size).color("#888");
        let mut notes = text(middle, 60.0, label, gray(14.0));
        let below = SMALL_TOP + SMALL;
        let _ = write!(
            notes,
            r##"<path d="M{middle} {}V{}M{middle} {}V{}" stroke="#aaa"/>"##,
            SMALL_TOP - 30.0,
            SMALL_TOP - 8.0,
            below + 8.0,
            below + 40.0
        );
        let mut parts = Vec::new();
        for (at, x) in [(left, middle - SMALL), (right, middle)] {
            let trimmed = 2.0f64.mul_add(-BLEED, PAGE);
            parts.push(Part {
                svg: self.leaf(leaves[at], [BLEED, BLEED, trimmed, trimmed]),
                at: [x, SMALL_TOP, SMALL, SMALL],
            });
            let note = format!(
                "booklet page {} of {}  ·  {}",
                at + 1,
                leaves.len(),
                leaves[at].name()
            );
            notes.push_str(&text(x + SMALL / 2.0, below + 26.0, &note, gray(13.0)));
        }
        let whole = [0.0, 0.0, width, height];
        parts.push(Part {
            svg: document("", &notes, whole),
            at: whole,
        });
        Sheet {
            width,
            height,
            trim: 0.0,
            parts,
        }
    }
}

impl Leaf {
    fn name(self) -> String {
        match self {
            Self::Front => "front cover".into(),
            Self::Story(i, Side::Left) => format!("story page {}", 2 * i + 1),
            Self::Story(i, Side::Right) => format!("story page {}", 2 * i + 2),
            Self::Meet => "meet the Psy-Ents".into(),
            Self::More => "more adventures".into(),
            Self::Blank => "blank".into(),
            Self::Back => "back cover".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bind::lettering::Lettering;
    use crate::bind::verse::lay_out;
    use crate::scaffold::book::Spread;
    use anyhow::Result;

    fn volume(spreads: usize) -> Result<Volume> {
        let letters = Lettering::new()?;
        let story = (1..=spreads)
            .map(|number| Story {
                number,
                over: Overlay::default(),
                verse: lay_out(
                    &Spread {
                        word: String::new(),
                        lines: vec![format!("verse {number}")],
                        place: "top right".into(),
                        pic: String::new(),
                    },
                    &letters,
                ),
            })
            .collect();
        Ok(Volume {
            title: "Go".into(),
            front: String::new(),
            story,
            meet: String::new(),
            more: String::new(),
            back: String::new(),
        })
    }

    #[test]
    fn twelve_spreads_make_the_version_3_page_counts() -> Result<()> {
        let v = volume(12)?;
        assert_eq!(
            (v.pages().len(), v.spreads().len(), v.booklet().len()),
            (28, 14, 14)
        );
        // Words are only on the page they are printed on.
        assert!(!v.pages()[1].parts[0].svg.contains("verse 1"));
        assert!(v.pages()[2].parts[0].svg.contains("verse 1"));
        Ok(())
    }

    #[test]
    fn a_folded_booklet_reads_in_order() -> Result<()> {
        for spreads in [2, 3, 12] {
            let v = volume(spreads)?;
            let sheets = v.booklet().len() / 2;
            let count = v.folded().len();
            assert_eq!(count, sheets * 4);
            assert_eq!(v.folded().last(), Some(&Leaf::Back));
            // Fold the stack: walk the right halves of the fronts and left
            // halves of the backs inward, then the rest outward.
            let number = |side: &Sheet, right: usize| {
                let notes = &side.parts[2].svg;
                notes
                    .match_indices("booklet page ")
                    .nth(right)
                    .and_then(|(at, m)| notes[at + m.len()..].split(' ').next())
                    .and_then(|n| n.parse::<usize>().ok())
            };
            let sides = v.booklet();
            let mut read = Vec::new();
            for s in 0..sheets {
                read.extend([number(&sides[2 * s], 1), number(&sides[2 * s + 1], 0)]);
            }
            for s in (0..sheets).rev() {
                read.extend([number(&sides[2 * s + 1], 1), number(&sides[2 * s], 0)]);
            }
            assert_eq!(read, (1..=count).map(Some).collect::<Vec<_>>());
        }
        Ok(())
    }
}
