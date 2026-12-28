//! Calls into the browser for the pages. They go through `web_sys`, never
//! `document::eval` or `document::Title`: those run a string as JavaScript,
//! which pane's Content-Security-Policy (`public/_headers`) refuses.

use web_sys::wasm_bindgen::JsCast;

fn element(id: &str) -> Option<web_sys::Element> {
    web_sys::window()?.document()?.get_element_by_id(id)
}

/// Shows the element full screen, if the browser lets it (an iPhone doesn't).
pub fn full_screen(id: &str) {
    let Some(element) = element(id) else {
        return;
    };
    // Calling a method the browser lacks would stop the app.
    let has = js_sys::Reflect::has(&element, &"requestFullscreen".into()).unwrap_or(false);
    if has {
        // Refused, the slides just stay in the page.
        let _ = element.request_fullscreen();
    }
}

/// Gives the page inside the frame the keyboard.
pub fn focus_frame(id: &str) {
    let window = element(id)
        .and_then(|e| e.dyn_into::<web_sys::HtmlIFrameElement>().ok())
        .and_then(|frame| frame.content_window());
    if let Some(window) = window {
        // Refused, a click in the frame does the same.
        let _ = window.focus();
    }
}

/// Copies the text. The clipboard exists only on a secure page.
pub fn copy(text: &str) {
    if let Some(window) = web_sys::window().filter(web_sys::Window::is_secure_context) {
        let _ = window.navigator().clipboard().write_text(text);
    }
}
