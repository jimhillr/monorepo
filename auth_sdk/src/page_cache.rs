//! Keeps the browser from bringing a signed-out page back signed in.
//!
//! A browser may keep the page it leaves in memory (the back/forward
//! cache), with everything the app held, the access token included. On a
//! shared device the Back button would then show the last person signed in
//! again.

use web_sys::PageTransitionEvent;
use web_sys::wasm_bindgen::JsCast;
use web_sys::wasm_bindgen::closure::Closure;

use crate::provider::AuthError;

/// Call as the person signs out, before the browser leaves the page: the
/// page is hidden as it is put away, and if the browser ever brings it back
/// from memory it reloads, which starts the app with nobody signed in.
///
/// # Errors
///
/// When the browser won't add the listeners. The caller still signs out.
pub(crate) fn never_restore() -> Result<(), AuthError> {
    listen("pagehide", |_| hide_page())?;
    listen("pageshow", |event| {
        if event.persisted()
            && let Some(window) = web_sys::window()
        {
            // Nothing to do if it fails: the page stays hidden.
            let _ = window.location().reload();
        }
    })
}

/// Hides the whole page, so not even one frame of it shows on the way back.
fn hide_page() {
    if let Some(root) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
    {
        let _ = root.set_attribute("hidden", "");
    }
}

/// Adds a page transition listener that lasts as long as the page.
fn listen(
    event: &str,
    on_event: impl FnMut(PageTransitionEvent) + 'static,
) -> Result<(), AuthError> {
    let failed = || AuthError::BrowserApiError(format!("failed to listen for {event}"));
    let listener = Closure::<dyn FnMut(PageTransitionEvent)>::new(on_event);
    web_sys::window()
        .ok_or_else(failed)?
        .add_event_listener_with_callback(event, listener.as_ref().unchecked_ref())
        .map_err(|_| failed())?;
    listener.forget();
    Ok(())
}
