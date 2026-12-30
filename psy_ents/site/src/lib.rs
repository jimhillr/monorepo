//! The Psy-Ents website: the project's story, and every book as a flip book.
//!
//! - [`books`] reads which editions of each book are on the site.
//! - [`downloads`] finds the PDFs people can keep or print.
//! - [`manuscript`] reads an edition's words.
//! - [`pack`] makes and opens the zip that holds a book's page pictures.
//! - [`pages`] holds the Dioxus components and renders whole documents.
//! - [`site`] writes every file the Pages project serves.

pub mod book_page;
pub mod books;
pub mod downloads;
pub mod manuscript;
pub mod markdown;
pub mod pack;
pub mod pages;
pub mod shell;
pub mod site;

/// The production origin of every canonical URL, sitemap entry and Open
/// Graph tag, from `../docs/product.toml` (`build.rs`).
pub const SITE_URL: &str = env!("PRODUCT_ORIGIN");

/// The site's name.
pub const SITE_NAME: &str = "The Psy-Ents";

/// Where people write about privacy or anything else, from the same file.
pub const MAIL: &str = env!("PRODUCT_MAIL");
