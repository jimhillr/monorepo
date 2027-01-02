//! The app's pages and the layout around them.

mod book;
mod book_keys;
pub mod head;
mod header;
mod home;
mod markdown;
mod not_found;
mod plan;
mod privacy;
mod recipe;
mod sidebar;
#[cfg(test)]
pub mod test_page;

#[cfg(not(target_arch = "wasm32"))]
pub use book::book_pages;
pub use book::{Book, BookStart};
pub use head::PageHead;
pub use header::Header;
pub use home::Home;
pub use markdown::MarkdownBlocks;
pub use not_found::PageNotFound;
pub use plan::Plan;
pub use privacy::{Footer, Privacy};
pub use recipe::Recipe;
pub use sidebar::Sidebar;
