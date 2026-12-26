//! The Setup links page (plan section 4, item 4, and section 5; sparkhill
//! decision 0004): an expert picks a choice for each mode Blue Eel declares
//! and gets a link and a QR code that set them on a learner's device. The
//! link is written by `sparkhill_tracing::setup_link`, the same code Blue
//! Eel reads it with, and the QR code is drawn here, so nothing about the
//! link leaves this page: no server, no QR service.

use dioxus::prelude::*;
use qrcodegen::{QrCode, QrCodeEcc};
use sparkhill_tracing::modes::{DECLARED, ModeDeclaration};
use sparkhill_tracing::setup_link::Setup;
use std::fmt::Write as _;

/// Blue Eel's address, which every setup link opens.
pub const BLUE_EEL: &str = "https://blue-eel.jimhillr.com";

/// The quiet margin round a QR code, in modules, as the standard asks.
const QUIET: i32 = 4;

/// A setup with every declared mode on its default.
#[must_use]
pub fn defaults() -> Setup {
    DECLARED.into_iter().fold(Setup::default(), |setup, mode| {
        setup.with(mode.key, mode.default)
    })
}

/// `link` as a QR code in SVG: its size in modules and one path of dark
/// squares, or `None` if the link is too long for a QR code.
#[must_use]
pub fn qr_path(link: &str) -> Option<(i32, String)> {
    let qr = QrCode::encode_text(link, QrCodeEcc::Medium).ok()?;
    let size = qr.size();
    let mut path = String::new();
    for y in 0..size {
        for x in 0..size {
            if qr.get_module(x, y) {
                let _ = write!(path, "M{},{}h1v1h-1z", x + QUIET, y + QUIET);
            }
        }
    }
    Some((size + 2 * QUIET, path))
}

/// The choice `setup` holds for `mode`, or its default.
fn choice_of(setup: &Setup, mode: &ModeDeclaration) -> &'static str {
    setup
        .choices
        .iter()
        .find(|(m, _)| m.key == mode.key)
        .map_or(mode.default, |(_, choice)| choice)
}

/// The Setup links page. It starts from the modes the Practice lab sent
/// (sparkhill decision 0007 item 3), or every default.
#[component]
pub fn SetupPage() -> Element {
    let seed = try_use_context::<crate::experts::ExpertState>().and_then(|s| (s.setup_seed)());
    let mut setup = use_signal(move || seed.unwrap_or_else(defaults));
    let current = setup();
    let link = current.link(BLUE_EEL);
    let qr = qr_path(&link);
    rsx! {
        h1 { "Setup links" }
        p { class: "manage-lead",
            "Pick how Blue Eel should work for one learner, then open the link or scan the code on their tablet. Blue Eel asks which learner it is for and keeps the choices on that device. Nothing about the learner is sent anywhere."
        }
        form { class: "setup-modes", onsubmit: move |e: FormEvent| e.prevent_default(),
            for mode in crate::modes::offered() {
                label { key: "{mode.key}", class: "setup-mode",
                    span { class: "setup-mode-name", "{mode.name}" }
                    span { class: "setup-mode-what", "{mode.description}" }
                    select {
                        name: "{mode.key}",
                        onchange: move |e| setup.set(setup().with(mode.key, &e.value())),
                        for (choice, what) in mode.choices.iter().copied() {
                            option {
                                key: "{choice}",
                                value: "{choice}",
                                selected: choice_of(&current, mode) == choice,
                                "{choice}: {what}"
                            }
                        }
                    }
                }
            }
        }
        section { class: "setup-link", "aria-label": "Setup link",
            if let Some((size, path)) = qr {
                svg {
                    class: "setup-qr",
                    role: "img",
                    "aria-label": "QR code of the setup link",
                    "viewBox": "0 0 {size} {size}",
                    "shape-rendering": "crispEdges",
                    rect { width: "{size}", height: "{size}", fill: "#ffffff" }
                    path { d: "{path}", fill: "#000000" }
                }
            }
            div { class: "setup-link-words",
                p { "Scan the code with the learner's tablet, or send them this link:" }
                p { code { class: "setup-link-text", "{link}" } }
                a { class: "manage-button", href: "{link}", target: "_blank", rel: "noopener noreferrer", "Open the link" }
                p { class: "manage-note",
                    "Anyone with the link can set these choices on their own device. They change only how Blue Eel checks and shows letters, never what anyone can see or do."
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render() -> String {
        let mut dom = VirtualDom::new(SetupPage);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom).replace("&#39;", "'")
    }

    #[test]
    fn the_page_starts_with_every_declared_mode_on_its_default() {
        let html = render();
        for mode in crate::modes::offered() {
            assert!(
                html.contains(&format!("name=\"{}\"", mode.key)),
                "{}",
                mode.key
            );
            assert!(
                html.contains(&format!("value=\"{}\" selected=true", mode.default)),
                "{}",
                mode.key
            );
        }
        let link = defaults().link(BLUE_EEL);
        assert!(link.starts_with("https://blue-eel.jimhillr.com/#setup=v1;tracing-check=points;"));
        assert!(html.contains(&link), "the link is shown");
        assert!(html.contains("aria-label=\"QR code of the setup link\""));
    }

    #[test]
    fn every_choice_fits_in_a_qr_code() {
        let mut setup = Setup::default();
        for mode in DECLARED {
            let longest = mode
                .choices
                .iter()
                .map(|(choice, _)| *choice)
                .max_by_key(|choice| choice.len())
                .unwrap_or(mode.default);
            setup = setup.with(mode.key, longest);
        }
        let (size, path) = qr_path(&setup.link(BLUE_EEL)).expect("fits");
        assert!(size > 2 * QUIET && size < 80, "{size}");
        assert!(path.starts_with('M') && path.ends_with('z'));
    }

    #[test]
    fn the_qr_code_is_the_link_and_nothing_else() {
        let link = defaults().link(BLUE_EEL);
        let qr = QrCode::encode_text(&link, QrCodeEcc::Medium).expect("fits");
        let (size, path) = qr_path(&link).expect("fits");
        assert_eq!(size, qr.size() + 2 * QUIET);
        let dark = (0..qr.size())
            .flat_map(|y| (0..qr.size()).map(move |x| (x, y)))
            .filter(|&(x, y)| qr.get_module(x, y))
            .count();
        assert_eq!(path.matches('M').count(), dark);
    }

    #[test]
    fn the_page_sends_nothing() {
        let html = render();
        assert!(!html.contains("api.qrserver"));
        assert!(!html.contains("chart.googleapis"));
        assert!(!html.contains("github"));
        assert!(!html.contains("<script"));
    }
}
