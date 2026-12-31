//! Turning the book's pages from the keyboard, wherever focus is: a reader
//! who has just opened the book, or answered the consent banner, has clicked
//! nothing in it, so a handler on the viewer alone would hear no keys.

use dioxus::prelude::*;

/// The page `key` turns to from `page` of `last`, or `None` when it turns
/// nothing: another key, or already at that end of the book.
pub fn page_for_key(key: &str, page: usize, last: usize) -> Option<usize> {
    let to = match key {
        "ArrowRight" | "PageDown" => page + 1,
        "ArrowLeft" | "PageUp" => page.saturating_sub(1),
        "Home" => 1,
        "End" => last,
        _ => return None,
    };
    ((1..=last).contains(&to) && to != page).then_some(to)
}

/// Calls `on_key` with the name of each key pressed while the component is
/// on screen, except a key that belongs to the browser or to a form field.
#[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
pub fn use_document_keys(on_key: Callback<String>) {
    #[cfg(target_arch = "wasm32")]
    use_hook(|| std::rc::Rc::new(web::KeyListener::start(on_key)));
}

#[cfg(target_arch = "wasm32")]
mod web {
    use dioxus::prelude::Callback;
    use web_sys::wasm_bindgen::{JsCast, closure::Closure};
    use web_sys::{Document, Element, KeyboardEvent};

    /// A `keydown` listener on the document, removed when dropped.
    pub struct KeyListener {
        document: Option<Document>,
        listener: Closure<dyn FnMut(KeyboardEvent)>,
    }

    impl KeyListener {
        pub fn start(on_key: Callback<String>) -> Self {
            let listener = Closure::new(move |event: KeyboardEvent| {
                if !is_someone_elses(&event) {
                    on_key.call(event.key());
                }
            });
            let document = web_sys::window().and_then(|window| window.document());
            if let Some(document) = &document {
                // Without the listener the page links still turn the pages.
                let _ = document
                    .add_event_listener_with_callback("keydown", listener.as_ref().unchecked_ref());
            }
            Self { document, listener }
        }
    }

    impl Drop for KeyListener {
        fn drop(&mut self) {
            if let Some(document) = &self.document {
                let _ = document.remove_event_listener_with_callback(
                    "keydown",
                    self.listener.as_ref().unchecked_ref(),
                );
            }
        }
    }

    /// Whether the key is a browser shortcut (Alt+Left goes back) or typed
    /// into a form field or a dialog.
    fn is_someone_elses(event: &KeyboardEvent) -> bool {
        event.alt_key()
            || event.ctrl_key()
            || event.meta_key()
            || event.shift_key()
            || event
                .target()
                .and_then(|target| target.dyn_into::<Element>().ok())
                .and_then(|element| {
                    element
                        .closest("input, select, textarea, dialog")
                        .ok()
                        .flatten()
                })
                .is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::page_for_key;

    #[test]
    fn arrows_turn_one_page_and_stop_at_the_covers() {
        assert_eq!(page_for_key("ArrowRight", 1, 9), Some(2));
        assert_eq!(page_for_key("ArrowLeft", 2, 9), Some(1));
        assert_eq!(page_for_key("ArrowLeft", 1, 9), None);
        assert_eq!(page_for_key("ArrowRight", 9, 9), None);
    }

    #[test]
    fn home_and_end_jump_and_other_keys_do_nothing() {
        assert_eq!(page_for_key("Home", 5, 9), Some(1));
        assert_eq!(page_for_key("End", 5, 9), Some(9));
        assert_eq!(page_for_key("End", 9, 9), None);
        assert_eq!(page_for_key("Enter", 5, 9), None);
    }
}
