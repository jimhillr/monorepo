//! The Psy-Ents flip book. The page arrives with every picture and word in
//! its HTML and works without this; the reader takes those same pictures and
//! makes them turn like a book: drag, swipe, tap, arrow keys, buttons or the
//! slider. It keeps nothing and sends nothing.
//!
//! - [`turn`] is the book's shape and motion, with no browser in it.
//! - [`stage`] draws a moment of it on the page.
//! - [`reader`] listens and animates.

pub mod reader;
pub mod stage;
pub mod turn;

use wasm_bindgen::prelude::*;

/// Called by the script tag's module once the page is parsed.
///
/// # Errors
/// When the browser refuses a listener. A page with no book is not an error.
#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return Ok(());
    };
    match stage::Stage::find(&document) {
        Some(stage) => reader::open(stage),
        None => Ok(()),
    }
}
