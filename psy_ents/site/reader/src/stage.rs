//! The parts of the page the book is made of, and drawing one moment on them.

use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlAnchorElement, HtmlElement, HtmlInputElement};

use crate::turn::{self, Layout, Scene, Side};

/// How many views ahead and behind load their pictures early.
const NEAR: usize = 2;

pub struct Stage {
    pub root: HtmlElement,
    /// The book itself, whose size is the size of a view.
    pub book: HtmlElement,
    pub back: HtmlElement,
    pub next: HtmlElement,
    pub full: HtmlElement,
    pub slider: HtmlInputElement,
    counter: HtmlElement,
    pages: Vec<HtmlElement>,
    verses: Vec<(usize, HtmlElement)>,
    /// The version picker's links, outside the book.
    versions: Vec<HtmlAnchorElement>,
}

fn all(root: &Element, selector: &str) -> Vec<HtmlElement> {
    let Ok(nodes) = root.query_selector_all(selector) else {
        return Vec::new();
    };
    (0..nodes.length())
        .filter_map(|i| nodes.item(i)?.dyn_into().ok())
        .collect()
}

impl Stage {
    /// The book on this page, if it has one.
    pub fn find(document: &Document) -> Option<Self> {
        let root: HtmlElement = document.query_selector(".reader").ok()??.dyn_into().ok()?;
        let one = |selector| all(&root, selector).into_iter().next();
        let pages = all(&root, ".page");
        if pages.is_empty() {
            return None;
        }
        let verses = all(&root, ".verse")
            .into_iter()
            .filter_map(|v| Some((v.get_attribute("data-first")?.parse().ok()?, v)))
            .collect();
        let versions = document.document_element().map(|page| {
            let links = all(&page, ".versions a").into_iter();
            links.filter_map(|a| a.dyn_into().ok()).collect()
        });
        Some(Self {
            versions: versions.unwrap_or_default(),
            book: one(".pages")?,
            back: one(".turn-back")?,
            next: one(".turn-next")?,
            full: one(".full")?,
            slider: one(".slider")?.dyn_into().ok()?,
            counter: one(".counter")?,
            pages,
            verses,
            root,
        })
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.pages.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pages.is_empty()
    }

    /// Turn the strip of pictures into a book.
    pub fn dress(&self, layout: Layout) {
        let class = match layout {
            Layout::Single => "reader flip single",
            Layout::Spread => "reader flip spread",
        };
        self.root.set_class_name(class);
        let last = layout.views(self.len()).saturating_sub(1);
        self.slider.set_max(&last.to_string());
    }

    /// Draw one moment.
    pub fn draw(&self, scene: &Scene) {
        let shift = format!("translateX({:.3}%)", scene.shift * 50.0);
        let _ = self.book.style().set_property("transform", &shift);
        for (i, page) in self.pages.iter().enumerate() {
            let Some(pose) = scene.poses.iter().find(|p| p.page == i) else {
                page.set_class_name("page");
                continue;
            };
            page.set_class_name(match (pose.side, pose.turning) {
                (Side::Left, false) => "page on left",
                (Side::Right, false) => "page on right",
                (Side::Left, true) => "page on left turning",
                (Side::Right, true) => "page on right turning",
            });
            let style = page.style();
            let turn = format!("rotateY({:.2}deg)", pose.angle);
            let _ = style.set_property("transform", &turn);
            let shade = pose.angle.to_radians().sin().abs() * 0.45;
            let _ = style.set_property("--shade", &format!("{shade:.3}"));
        }
    }

    /// Say where the reader is, once the book lies still.
    pub fn settle(&self, layout: Layout, view: usize) {
        let pages = self.len();
        let shown = layout.pages(view, pages);
        let label = turn::label(layout, view, pages);
        self.counter.set_text_content(Some(&label));
        self.slider.set_value(&view.to_string());
        let _ = self.slider.set_attribute("aria-valuetext", &label);
        let end = |button: &HtmlElement, at_end: bool| {
            let _ = button.set_attribute("aria-disabled", if at_end { "true" } else { "false" });
        };
        end(&self.back, view == 0);
        end(&self.next, view + 1 == layout.views(pages));
        for (first, verse) in &self.verses {
            let here = shown
                .iter()
                .flatten()
                .any(|p| p == first || *p == first + 1);
            verse.set_hidden(!here);
        }
        self.load_near(layout, view);
    }

    /// Point the version picker at `place` in the other versions, so picking
    /// one opens it on the same page.
    pub fn point_versions(&self, place: &str) {
        for link in &self.versions {
            link.set_hash(place);
        }
    }

    /// Lay out the pages a turn or two away, still unseen. The browser fetches
    /// a lazy picture once its page is laid out, so the rest cost nothing.
    fn load_near(&self, layout: Layout, view: usize) {
        for near in view.saturating_sub(NEAR)..=view + NEAR {
            for page in layout.pages(near, self.len()).into_iter().flatten() {
                if let Some(page) = self.pages.get(page) {
                    let _ = page.style().set_property("display", "block");
                }
            }
        }
    }
}
