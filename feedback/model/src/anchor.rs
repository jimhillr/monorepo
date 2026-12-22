//! Where a review pin is, and where it lands on a later build.
//!
//! A pin re-anchors by its selector, then by its element's text, then by
//! its position; when none finds the element, it shows as "moved" at its
//! old position rather than disappearing (the eval engine plan, as
//! Vercel's comments do). The toolbar reads the page into [`Element`]s;
//! this module only decides, so it is tested without a browser.

use serde::{Deserialize, Serialize};

use crate::{Error, check};

const MAX_SELECTOR: usize = 500;
const MAX_TEXT: usize = 200;
const MAX_ROLE: usize = 40;
const MAX_VIEWPORT: u32 = 20_000;

/// Where a comment was left on a web page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Anchor {
    /// The page's path, without query string or fragment.
    pub url: String,
    /// A CSS selector path to the element.
    pub selector: String,
    /// The element's text, cut to 200 characters; empty when it has none.
    #[serde(default)]
    pub text: String,
    /// The element's ARIA role, when it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// Where the click was inside the element, each 0 to 1 of its width
    /// and height.
    pub offset: [f64; 2],
    /// The viewport's width and height in CSS pixels.
    pub viewport: [u32; 2],
    /// The click in page coordinates (CSS pixels from the page's top left,
    /// scroll included), for the position step and for showing a moved pin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub point: Option<[f64; 2]>,
}

impl Anchor {
    /// The anchor with every field checked.
    ///
    /// # Errors
    /// When a field breaks its rule.
    pub fn checked(self) -> Result<Self, Error> {
        let fraction = |value: f64| (0.0..=1.0).contains(&value);
        if !self.offset.iter().copied().all(fraction) {
            return Err(Error::field("offset", "two numbers from 0 to 1"));
        }
        if !self
            .viewport
            .iter()
            .all(|size| (1..=MAX_VIEWPORT).contains(size))
        {
            return Err(Error::field(
                "viewport",
                format!("two sizes from 1 to {MAX_VIEWPORT}"),
            ));
        }
        if let Some(point) = self.point
            && !point.iter().all(|value| value.is_finite() && *value >= 0.0)
        {
            return Err(Error::field("point", "two finite numbers, 0 or more"));
        }
        if self.selector.trim().is_empty() || self.selector.len() > MAX_SELECTOR {
            return Err(Error::field(
                "selector",
                format!("1 to {MAX_SELECTOR} bytes"),
            ));
        }
        if let Some(role) = &self.role {
            check::name("role", role, MAX_ROLE)?;
        }
        Ok(Self {
            url: check::page(&self.url)?,
            text: self.text.chars().take(MAX_TEXT).collect(),
            ..self
        })
    }
}

/// A box on the page, in page coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    fn contains(&self, [x, y]: [f64; 2]) -> bool {
        x >= self.x && x <= self.x + self.width && y >= self.y && y <= self.y + self.height
    }

    fn area(&self) -> f64 {
        self.width * self.height
    }
}

/// One element of the page as the toolbar reads it now.
#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    /// The element's own selector path, built the same way as
    /// [`Anchor::selector`].
    pub selector: String,
    pub text: String,
    pub role: Option<String>,
    pub rect: Rect,
}

/// Where a pin lands on the page now: the index of its element in the
/// list given to [`reanchor`] and the step that found it, or moved.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Placement {
    Selector(usize),
    Text(usize),
    Position(usize),
    /// The element is gone; show the pin at its old page position, if the
    /// comment has one.
    Moved {
        at: Option<[f64; 2]>,
    },
}

impl Placement {
    /// Where to draw the pin, in page coordinates.
    #[must_use]
    pub fn pin(&self, anchor: &Anchor, page: &[Element]) -> Option<[f64; 2]> {
        let index = match *self {
            Placement::Selector(index) | Placement::Text(index) | Placement::Position(index) => {
                index
            }
            Placement::Moved { at } => return at,
        };
        let rect = page.get(index)?.rect;
        Some([
            rect.x + anchor.offset[0] * rect.width,
            rect.y + anchor.offset[1] * rect.height,
        ])
    }

    /// Whether the pin's element is gone.
    #[must_use]
    pub fn is_moved(&self) -> bool {
        matches!(self, Placement::Moved { .. })
    }
}

/// Finds a pin's element on the page now: by selector, then text, then
/// position, else moved.
///
/// - **Selector**: the one element with the anchor's selector; when
///   several share it, the one of those whose text matches, if just one.
/// - **Text**: the one element with the anchor's (non-empty) text and,
///   when the anchor has a role, the same role.
/// - **Position**: the smallest element under the old click point with
///   the same role, when the anchor has a point and a role. Without a role
///   a position alone would pick whatever box is there, so it is skipped.
#[must_use]
pub fn reanchor(anchor: &Anchor, page: &[Element]) -> Placement {
    let same_role = |element: &Element| anchor.role.is_none() || element.role == anchor.role;
    let by_selector: Vec<usize> = indexes(page, |e| e.selector == anchor.selector);
    match by_selector.as_slice() {
        [one] => return Placement::Selector(*one),
        [] => {}
        many => {
            let texts: Vec<usize> = many
                .iter()
                .copied()
                .filter(|&i| !anchor.text.is_empty() && page[i].text == anchor.text)
                .collect();
            if let [one] = texts.as_slice() {
                return Placement::Selector(*one);
            }
        }
    }
    if !anchor.text.is_empty()
        && let [one] = indexes(page, |e| e.text == anchor.text && same_role(e)).as_slice()
    {
        return Placement::Text(*one);
    }
    if let (Some(point), Some(_)) = (anchor.point, &anchor.role) {
        let under = page
            .iter()
            .enumerate()
            .filter(|(_, e)| same_role(e) && e.rect.contains(point))
            .min_by(|(_, a), (_, b)| a.rect.area().total_cmp(&b.rect.area()));
        if let Some((index, _)) = under {
            return Placement::Position(index);
        }
    }
    Placement::Moved { at: anchor.point }
}

fn indexes(page: &[Element], keep: impl Fn(&Element) -> bool) -> Vec<usize> {
    page.iter()
        .enumerate()
        .filter(|(_, element)| keep(element))
        .map(|(index, _)| index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn anchor() -> Anchor {
        Anchor {
            url: "/recipes/42".into(),
            selector: "header > nav > a:nth-child(2)".into(),
            text: "Shopping list".into(),
            role: Some("link".into()),
            offset: [0.5, 0.5],
            viewport: [390, 844],
            point: Some([150.0, 20.0]),
        }
    }

    fn element(selector: &str, text: &str, role: Option<&str>, rect: [f64; 4]) -> Element {
        Element {
            selector: selector.into(),
            text: text.into(),
            role: role.map(Into::into),
            rect: Rect {
                x: rect[0],
                y: rect[1],
                width: rect[2],
                height: rect[3],
            },
        }
    }

    #[test]
    fn the_selector_wins_first() {
        let page = [
            element("main", "", None, [0.0, 0.0, 390.0, 800.0]),
            element(
                "header > nav > a:nth-child(2)",
                "Groceries",
                Some("link"),
                [100.0, 0.0, 100.0, 40.0],
            ),
        ];
        let placement = reanchor(&anchor(), &page);
        assert_eq!(placement, Placement::Selector(1));
        assert_eq!(placement.pin(&anchor(), &page), Some([150.0, 20.0]));
    }

    #[test]
    fn a_shared_selector_is_told_apart_by_text() {
        let page = [
            element(
                "header > nav > a:nth-child(2)",
                "Recipes",
                Some("link"),
                [0.0, 0.0, 10.0, 10.0],
            ),
            element(
                "header > nav > a:nth-child(2)",
                "Shopping list",
                Some("link"),
                [0.0, 50.0, 10.0, 10.0],
            ),
        ];
        assert_eq!(reanchor(&anchor(), &page), Placement::Selector(1));
    }

    #[test]
    fn then_the_text() {
        let page = [
            element(
                "nav > a:nth-child(1)",
                "Recipes",
                Some("link"),
                [0.0, 0.0, 90.0, 40.0],
            ),
            element(
                "nav > a:nth-child(3)",
                "Shopping list",
                Some("link"),
                [200.0, 0.0, 120.0, 40.0],
            ),
            // Same text, other role: not the pin's element.
            element(
                "h2",
                "Shopping list",
                Some("heading"),
                [0.0, 300.0, 390.0, 40.0],
            ),
        ];
        assert_eq!(reanchor(&anchor(), &page), Placement::Text(1));
    }

    #[test]
    fn then_the_position() {
        let page = [
            element("body", "", None, [0.0, 0.0, 390.0, 2000.0]),
            element(
                "nav > a.big",
                "Lists",
                Some("link"),
                [0.0, 0.0, 390.0, 60.0],
            ),
            element(
                "nav > a.small",
                "Shop",
                Some("link"),
                [120.0, 0.0, 80.0, 40.0],
            ),
        ];
        assert_eq!(reanchor(&anchor(), &page), Placement::Position(2));
    }

    #[test]
    fn a_gone_element_shows_moved_at_its_old_place() {
        let page = [element(
            "footer",
            "About",
            Some("contentinfo"),
            [0.0, 900.0, 390.0, 80.0],
        )];
        let placement = reanchor(&anchor(), &page);
        assert!(placement.is_moved());
        assert_eq!(placement.pin(&anchor(), &page), Some([150.0, 20.0]));
        // Without a role, position alone is not trusted.
        let no_role = Anchor {
            role: None,
            text: String::new(),
            ..anchor()
        };
        let page = [element("div", "", None, [0.0, 0.0, 390.0, 800.0])];
        assert_eq!(
            reanchor(&no_role, &page),
            Placement::Moved {
                at: Some([150.0, 20.0])
            }
        );
        assert_eq!(
            reanchor(
                &Anchor {
                    point: None,
                    ..no_role
                },
                &[]
            ),
            Placement::Moved { at: None }
        );
    }

    #[test]
    fn anchors_are_checked() {
        assert!(anchor().checked().is_ok());
        let url = Anchor {
            url: "/r?token=x".into(),
            ..anchor()
        }
        .checked()
        .unwrap()
        .url;
        assert_eq!(url, "/r");
        assert!(
            Anchor {
                offset: [1.5, 0.0],
                ..anchor()
            }
            .checked()
            .is_err()
        );
        assert!(
            Anchor {
                offset: [f64::NAN, 0.0],
                ..anchor()
            }
            .checked()
            .is_err()
        );
        assert!(
            Anchor {
                viewport: [0, 844],
                ..anchor()
            }
            .checked()
            .is_err()
        );
        assert!(
            Anchor {
                point: Some([-1.0, 0.0]),
                ..anchor()
            }
            .checked()
            .is_err()
        );
        assert!(
            Anchor {
                selector: " ".into(),
                ..anchor()
            }
            .checked()
            .is_err()
        );
        assert!(
            Anchor {
                role: Some("a b".into()),
                ..anchor()
            }
            .checked()
            .is_err()
        );
        let text = Anchor {
            text: "x".repeat(300),
            ..anchor()
        }
        .checked()
        .unwrap()
        .text;
        assert_eq!(text.len(), MAX_TEXT);
    }
}
