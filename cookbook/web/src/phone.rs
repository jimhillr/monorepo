//! What the layout does differently on a phone: whether the window is
//! phone-width, and moving to the page's heading once the menu closes.

/// Whether the window is phone-width (768 px or less), where the sidebar is a
/// menu that starts closed.
#[cfg(target_arch = "wasm32")]
pub fn is_phone_width() -> bool {
    web_sys::window()
        .and_then(|window| window.inner_width().ok())
        .and_then(|width| width.as_f64())
        .is_some_and(|width| width <= 768.0)
}

/// Outside a browser there is no window, so never phone-width.
#[cfg(not(target_arch = "wasm32"))]
pub fn is_phone_width() -> bool {
    false
}

/// Scrolls to the top of the page and puts focus on its heading, so the
/// reader, or their screen reader, starts at the page they picked.
#[cfg(target_arch = "wasm32")]
pub fn focus_page_heading() {
    use web_sys::wasm_bindgen::JsCast;

    let Some(window) = web_sys::window() else {
        return;
    };
    window.scroll_to_with_x_and_y(0.0, 0.0);
    let heading = window
        .document()
        .and_then(|document| document.query_selector("#content h1").ok().flatten())
        .and_then(|heading| heading.dyn_into::<web_sys::HtmlElement>().ok());
    if let Some(heading) = heading {
        // Focusable from here, but not a stop for the Tab key.
        heading.set_tab_index(-1);
        // Focus is a courtesy: the page still shows if the browser refuses.
        let _ = heading.focus();
    }
}

/// Outside a browser there is nothing to focus.
#[cfg(not(target_arch = "wasm32"))]
pub fn focus_page_heading() {}
