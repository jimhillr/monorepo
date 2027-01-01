//! The site's addresses, and what each page is called.

// The Routable derive generates code that rustc flags as unreachable. The
// allow has to cover the generated impls, so it is the whole file's.
#![allow(unreachable_code)]

use dioxus::prelude::*;

use crate::views::about::About;
use crate::views::explore::Explore;
use crate::views::family_tree::FamilyTree;
use crate::views::history::History;
use crate::views::home::Home;
use crate::views::not_found::NotFound;
use crate::{CANONICAL_ORIGIN, WebNavbar, page_head};

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(WebNavbar)]
    #[route("/")]
    Home {},
    #[route("/about")]
    About {},
    #[route("/history")]
    History {},
    #[route("/explore")]
    Explore {},
    #[route("/family-tree")]
    FamilyTree {},
    // Last, so it only takes what no route above matches. The deploy answers
    // these addresses with 404 (`site.rs`).
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

impl Route {
    /// The page's title and description.
    pub fn head(&self) -> page_head::Head {
        match self {
            Self::Home {} => page_head::HOME,
            Self::About {} => page_head::ABOUT,
            Self::History {} => page_head::HISTORY,
            Self::Explore {} => page_head::EXPLORE,
            Self::FamilyTree {} => page_head::FAMILY_TREE,
            Self::NotFound { .. } => page_head::NOT_FOUND,
        }
    }

    /// The page's address on the canonical host. A page that isn't there has
    /// none.
    pub fn canonical(&self) -> Option<String> {
        match self {
            Self::NotFound { .. } => None,
            page => Some(format!("{CANONICAL_ORIGIN}{page}")),
        }
    }
}
