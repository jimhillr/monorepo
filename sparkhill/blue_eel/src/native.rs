//! Blue Eel as a native app (sparkhill decision 0009): the same screens as
//! the website, drawn in a window of their own by the system's web view.
//! Built with the `native` feature in place of `web`; everything the window
//! loads is in the program (`native/files.rs`).

pub mod answers;
#[cfg(any(target_os = "android", target_os = "ios", test))]
pub mod app_link;
pub mod back;
#[cfg(any(target_os = "android", target_os = "ios", test))]
pub mod chosen_files;
#[cfg(feature = "driven")]
pub mod driven;
mod files;
pub mod grown_up_check;
#[cfg(target_os = "ios")]
mod ipad;
#[cfg(target_os = "ios")]
pub mod ipad_files;
pub mod kept_file;
pub mod links;
mod page;
pub mod servers;
pub mod sign_in;
#[cfg(test)]
mod window_test;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
use dioxus::desktop::LogicalSize;
use dioxus::desktop::{Config, WindowBuilder, icon_from_memory, use_asset_handler};
use dioxus::prelude::*;

/// Opens `app` in Blue Eel's window; returns once it is closed.
pub fn launch(app: fn() -> Element) {
    protect_connections();
    servers::serve_the_shared_pages();
    LaunchBuilder::desktop().with_cfg(config()).launch(app);
}

/// Has every connection, the sign-in library's included, use the TLS code
/// with post-quantum key exchange (risk decision 0002).
fn protect_connections() {
    // An error means it is already so.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
}

/// Blue Eel's window: a tablet's size to start, no menu bar, and none of
/// the web view's own right-click menu.
fn config() -> Config {
    let window = WindowBuilder::new().with_title("Blue Eel");
    // A tablet gives the app its size.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let window = window
        .with_inner_size(LogicalSize::new(1024.0, 768.0))
        .with_min_inner_size(LogicalSize::new(360.0, 560.0));
    let config = Config::new()
        .with_window(window)
        .with_menu(None)
        .with_disable_context_menu(true)
        // The app's own page color, so nothing flashes before it draws.
        .with_background_color((0xf9, 0xf9, 0xf9, 0xff))
        .with_custom_index(page::html())
        .with_custom_protocol(files::SCHEME, |_, request| {
            files::answer(request.uri().path()).unwrap_or_else(files::missing)
        });
    match icon_from_memory(include_bytes!("../public/assets/icons/icon-192.png")) {
        Ok(icon) => config.with_icon(icon),
        // The window is the same without it.
        Err(_) => config,
    }
}

/// Answers the stylesheets a page links as it opens, such as the design
/// system look's, by the addresses the web app uses. The design system's
/// own are files `dx` puts beside the program, so Dioxus answers those.
pub fn use_files() {
    use_asset_handler("assets", |request, responder| {
        let path = request.uri().path();
        match files::answer(path) {
            Some(file) => responder.respond(file),
            None => match dioxus::asset_resolver::native::serve_asset(path) {
                Ok(file) => responder.respond(file),
                Err(_) => responder.respond(files::missing()),
            },
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn connections_offer_post_quantum_key_exchange_first() {
        super::protect_connections();
        let used = rustls::crypto::CryptoProvider::get_default().unwrap();
        assert_eq!(used.kx_groups[0].name(), rustls::NamedGroup::X25519MLKEM768);
    }
}
