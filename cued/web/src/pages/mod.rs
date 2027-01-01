//! One module per page: what it asks the Worker for, and how the answer
//! looks.

mod account;
mod agreement;
mod help;
mod invite;
mod partner;
mod privacy;
mod title;
mod up_next;
mod watched;
mod watchlist;

pub use account::{Account, Deleted};
pub use agreement::Agreed;
pub use help::{Help, Inbox, Support};
pub use invite::Invite;
pub use partner::Partner;
pub use privacy::Privacy;
pub use title::Title;
pub use up_next::UpNext;
pub use watched::Watched;
pub use watchlist::Watchlist;

use dioxus::prelude::*;

use crate::Route;

/// An address with no page.
#[component]
pub fn NotFound(path: Vec<String>) -> Element {
    let _ = path;
    rsx! {
        h1 { "There is no such page" }
        p {
            "Go to "
            Link { to: Route::Watchlist {}, "your watchlist" }
            "."
        }
    }
}
