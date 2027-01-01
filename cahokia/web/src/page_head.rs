//! Each page's title and description (WEB-101 in `standards/docs/web.md`):
//! the title names the page, then the site, and the description says what
//! the page offers in 70 to 160 characters, so no two pages share either.

/// A page's `<title>` and `<meta name="description">`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Head {
    pub title: &'static str,
    pub description: &'static str,
}

pub const HOME: Head = Head {
    title: "Discover your ancestors · Cahokia",
    description: "See your family's history at a glance. Cahokia draws a family tree you can move around, zoom and center on one person.",
};
pub const ABOUT: Head = Head {
    title: "About · Cahokia",
    description: "The ancient city the app is named after: Cahokia, near present-day Collinsville, Illinois, the largest settlement north of Mexico in its day.",
};
pub const HISTORY: Head = Head {
    title: "History · Cahokia",
    description: "How the city of Cahokia grew from around 600 CE, built Monks Mound, reached its peak by 1200 and was largely abandoned by 1400.",
};
pub const EXPLORE: Head = Head {
    title: "Explore · Cahokia",
    description: "What is planned for exploring the ancient city of Cahokia: Monks Mound, its artifacts, what archaeologists found and daily life there.",
};
pub const FAMILY_TREE: Head = Head {
    title: "Family Tree · Cahokia",
    description: "Try the family tree with a made-up sample family: press a person to see their ancestors and descendants, then move around and zoom.",
};
pub const NOT_FOUND: Head = Head {
    title: "Page not found · Cahokia",
    description: "There is nothing at this address. Go to the Cahokia home page, or try the family tree with its made-up sample family.",
};

/// Writes the page's title, description and canonical address into the
/// document's head. A page with no address of its own has no canonical link.
///
/// Set straight on the document. Not `document::Title`: Dioxus sets it
/// through `eval`, which the Content Security Policy refuses. Not
/// `document::Meta` or `document::Link` either: they add a second tag and
/// never update it, so the canonical link named the first page opened.
#[cfg(target_arch = "wasm32")]
pub fn set_head(head: Head, canonical: Option<&str>) {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    document.set_title(head.title);
    // index.html always has the tag.
    if let Ok(Some(meta)) = document.query_selector("meta[name=\"description\"]") {
        let _ = meta.set_attribute("content", head.description);
    }
    set_canonical(&document, canonical);
}

/// Points the one canonical link at `address`, or removes it.
#[cfg(target_arch = "wasm32")]
fn set_canonical(document: &web_sys::Document, address: Option<&str>) {
    let link = document.query_selector("link[rel=\"canonical\"]");
    match (link, address) {
        (Ok(Some(link)), Some(address)) => {
            let _ = link.set_attribute("href", address);
        }
        (Ok(Some(link)), None) => link.remove(),
        (Ok(None), Some(address)) => {
            if let (Ok(link), Ok(Some(head))) = (
                document.create_element("link"),
                document.query_selector("head"),
            ) {
                let _ = link.set_attribute("rel", "canonical");
                let _ = link.set_attribute("href", address);
                let _ = head.insert_adjacent_element("beforeend", &link);
            }
        }
        _ => {}
    }
}

/// Outside a browser there is no document: release writes the same words into
/// each page's file (`site.rs`).
#[cfg(not(target_arch = "wasm32"))]
pub fn set_head(_head: Head, _canonical: Option<&str>) {}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Head; 6] = [HOME, ABOUT, HISTORY, EXPLORE, FAMILY_TREE, NOT_FOUND];

    #[test]
    fn every_page_has_its_own_title_and_description() {
        for head in ALL {
            assert!(head.title.chars().count() <= 60, "{}", head.title);
            assert!(head.title.ends_with(" · Cahokia"), "{}", head.title);
            let length = head.description.chars().count();
            assert!(
                (70..=160).contains(&length),
                "{length}: {}",
                head.description
            );
        }
        for (i, a) in ALL.iter().enumerate() {
            for b in &ALL[i + 1..] {
                assert_ne!(a.title, b.title);
                assert_ne!(a.description, b.description);
            }
        }
    }

    /// `dx` writes `Dioxus.toml`'s title into index.html's `<title>`, so
    /// any text there too showed as "CahokiaCahokia".
    #[test]
    fn the_title_comes_from_dioxus_toml_alone() {
        let index = include_str!("../index.html");
        assert!(index.contains("<title></title>"));
        assert!(include_str!("../Dioxus.toml").contains("title = \"Cahokia\""));
        assert!(index.contains(&format!("content=\"{}\"", HOME.description)));
    }
}
