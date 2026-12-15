mod bevy_js;
mod canvas_js;
mod components;
mod experts;
#[cfg(test)]
mod flow_tests;
#[cfg(test)]
mod font;
mod guardian_mode;
mod learner_session;
mod look;
mod modes;
mod pages;
mod patterns;
mod place;
#[cfg(not(target_arch = "wasm32"))]
mod prerender;
mod progress;
mod query_history;
#[cfg(test)]
mod render_tests;
#[cfg(test)]
mod session_flow_tests;
mod settings;
mod setup;
#[cfg(test)]
mod setup_flow_tests;
mod share;
mod state;
mod technique;
#[cfg(test)]
mod test_device;
#[cfg(test)]
mod test_targets;

// Blue Eel's letters and checks live in their own crate (../tracing), with
// no Dioxus in them; these names keep `crate::letters` and the rest working.
use sparkhill_tracing::{labelled, letters, tracing_check};

use components::focus_trap;
use components::icon::Icon;
use components::learner_session::{SessionBar, SessionState};
use components::settings_panel::SettingsPanel;
use components::setup_prompt::SetupPrompt;
use design_system_icons::IconName;
use dioxus::document::eval;
use dioxus::prelude::*;
use experts::Experts;
use pages::{
    capital::Capital, congratulations::Congratulations, home::Home, letter::Letter,
    not_found::NotFound, word::Word,
};
use settings::Settings;
use std::rc::Rc;

fn main() {
    // Release prerenders each page on the build machine (src/prerender.rs).
    #[cfg(not(target_arch = "wasm32"))]
    {
        let args: Vec<String> = std::env::args().skip(1).collect();
        if let Some(("prerender", rest)) = args.split_first().map(|(a, r)| (a.as_str(), r)) {
            std::process::exit(prerender::run(rest));
        }
    }
    dioxus::launch(App);
}

pub use routes::Route;

/// The routes, in a module of their own so the lint allowance covers the
/// code `Routable` generates: the catch-all NotFound route matches every
/// address, so the parser it generates ends with a branch that can't be
/// reached, which an `allow` on the enum alone doesn't cover.
#[allow(unreachable_code)]
mod routes {
    use super::*;

    /// Application routes matching blue.eel.education's navigation structure
    #[derive(Clone, Routable, Debug, PartialEq)]
    pub enum Route {
        #[layout(Shell)]
        #[route("/")]
        Home {},
        #[route("/letter")]
        Letter {},
        #[route("/word")]
        Word {},
        #[route("/capital")]
        Capital {},
        #[route("/congratulations")]
        Congratulations {},
        /// The experts' and the admin's pages (`experts.rs`).
        #[route("/experts")]
        Experts {},
        /// Any other address, such as a mistyped link.
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
    }
}

/// Root application component: the router, on the renderer's history
/// with a link's query kept in the address (`query_history.rs`).
#[component]
fn App() -> Element {
    use_hook(|| {
        let history = dioxus::history::history();
        dioxus::history::provide_history_context(Rc::new(query_history::QueryKeeping(history)));
    });
    rsx! {
        Router::<Route> {}
    }
}

/// Counts the settings panel's saves, so an open practice page starts its
/// level again with the new settings.
#[derive(Clone, Copy)]
pub struct SettingsSaved(pub Signal<u32>);

/// The left menu's entries: where each goes, its name and what it is for.
/// The live app has Letter and Word Practice; capitals are this app's own.
fn practice_menu() -> [(Route, &'static str, &'static str); 3] {
    [
        (
            Route::Letter {},
            "Letter Practice",
            "Practice writing individual letters with assistance or freeform",
        ),
        (
            Route::Word {},
            "Word Practice",
            "Practice combining letters to form complete words",
        ),
        (
            Route::Capital {},
            "Capital Practice",
            "Practice writing capital letters",
        ),
    ]
}

/// The app's version, shown at the foot of the practice menu as on the live
/// app, so a teacher reporting a problem can say which one they have.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The font stack for the app's words: the letters font of a letter set
/// (it has only the letters and the space) before the device's own, or the
/// device's.
fn shell_font(letters: Option<modes::LetterSet>) -> String {
    const DEVICE: &str = "system-ui, -apple-system, sans-serif";
    match letters {
        Some(set) => format!("'{}', {DEVICE}", modes::letters_font_family(set)),
        None => DEVICE.to_string(),
    }
}

const HEADER_BUTTON: &str = "background: none; border: none; color: white; font-size: 1.5rem; line-height: 1; padding: 6px 10px; cursor: pointer; border-radius: 6px;";

/// Header, the left practice menu, the settings panel and page content,
/// around every route, as on the live app. It is a layout inside the router
/// because `Link` needs a parent router.
#[component]
fn Shell() -> Element {
    let mut menu_open = use_signal(|| false);
    let mut settings_open = use_signal(|| false);
    // The header buttons, so closing a drawer gives focus back to the
    // button that opened it (SPRK-010).
    let mut menu_button = use_signal(|| None::<Rc<MountedData>>);
    let mut settings_button = use_signal(|| None::<Rc<MountedData>>);
    let saved = use_context_provider(|| SettingsSaved(Signal::new(0))).0;
    // A guardian's timed learner session (src/learner_session.rs): while
    // it runs, the settings and setup links are hidden.
    let session = use_context_provider(SessionState::new);
    // An expert's sign-in (`experts.rs`), kept in memory for this load.
    use_context_provider(experts::ExpertState::new);
    let locked = (session.phase)().locked();
    // The font and letters modes (src/modes.rs): the letters font of the
    // learner's letter set, if they chose it, read again after every save
    // of the settings panel.
    let letters_font = use_resource(move || async move {
        let _ = saved();
        let chosen = Settings::parse(
            &eval(&settings::load_js())
                .join::<String>()
                .await
                .unwrap_or_default(),
        );
        let learner = settings::learner(&chosen);
        let font = eval(&modes::load_choice_js(&modes::LETTERS_FONT, &learner))
            .join::<String>()
            .await
            .unwrap_or_default();
        let set = eval(&modes::load_choice_js(&modes::LETTER_SET, &learner))
            .join::<String>()
            .await
            .unwrap_or_default();
        (modes::chosen(&modes::LETTERS_FONT, &font) == "letters")
            .then(|| modes::LetterSet::parse(&set))
    });
    let letters_font = letters_font().flatten();
    // The look mode (src/look.rs): the design system, if the learner chose
    // it, applied again after every save of the settings panel. The
    // experts' pages (src/experts.rs) are always on the design system.
    let on_experts = matches!(use_route::<Route>(), Route::Experts {});
    let mut experts_look = use_signal(|| on_experts);
    use_effect(use_reactive!(|on_experts| experts_look.set(on_experts)));
    use_resource(move || async move {
        let _ = saved();
        let experts = experts_look();
        let chosen = Settings::parse(
            &eval(&settings::load_js())
                .join::<String>()
                .await
                .unwrap_or_default(),
        );
        let choice = eval(&modes::load_choice_js(
            &look::LOOK,
            &settings::learner(&chosen),
        ))
        .join::<String>()
        .await
        .unwrap_or_default();
        eval(&look::apply_js(experts || look::design_system_on(&choice)));
    });

    let mut close_menu = move || {
        menu_open.set(false);
        refocus(menu_button);
    };
    let mut close_settings = move || {
        settings_open.set(false);
        refocus(settings_button);
    };

    rsx! {
        div {
            class: if letters_font.is_some() { "shell letters-font" } else { "shell" },
            style: "font-family: {shell_font(letters_font)}; min-height: 100vh; background-color: #f9f9f9;",

            header {
                class: "app-header",
                // One fixed height, which the practice page's height in
                // index.html counts on.
                style: "background-color: #178CA4; padding: 0 12px; height: 56px; box-sizing: border-box; display: flex; align-items: center; gap: 8px;",
                button {
                    r#type: "button",
                    aria_label: "Menu",
                    aria_expanded: "{menu_open}",
                    class: "header-button",
                    style: HEADER_BUTTON,
                    onmounted: move |e| menu_button.set(Some(e.data())),
                    onclick: move |_| menu_open.toggle(),
                    Icon { name: IconName::Menu }
                }
                Link {
                    to: Route::Home {},
                    class: "brand",
                    style: "color: white; text-decoration: none; font-size: 1.4rem; font-weight: 700;",
                    "Blue Eel"
                }
                div { style: "flex: 1;" }
                if !locked {
                button {
                    r#type: "button",
                    aria_label: "Settings",
                    aria_expanded: "{settings_open}",
                    class: "header-button",
                    style: HEADER_BUTTON,
                    onmounted: move |e| settings_button.set(Some(e.data())),
                    onclick: move |_| settings_open.toggle(),
                    Icon { name: IconName::More }
                }
                }
            }

            if menu_open() {
                div {
                    class: "drawer-backdrop",
                    style: "position: fixed; inset: 0; background: rgba(7, 42, 64, 0.35); z-index: 10;",
                    onclick: move |_| close_menu(),
                }
                // A modal dialog, as the settings panel is: it takes focus
                // when it opens, keeps Tab inside and closes on Escape.
                div {
                    role: "dialog",
                    aria_modal: "true",
                    aria_label: "Menu",
                    "data-trap": "menu",
                    class: "drawer menu-drawer",
                    tabindex: "-1",
                    onmounted: move |e| async move {
                        let _ = e.set_focus(true).await;
                    },
                    onkeydown: move |e| focus_trap::on_key(&e, "menu", close_menu),
                    style: "position: fixed; top: 0; left: 0; bottom: 0; width: 300px; max-width: 85vw; background: #F9F7F0; box-shadow: 2px 0 12px rgba(0,0,0,0.2); z-index: 20; padding: 12px 0; box-sizing: border-box; overflow-y: auto; display: flex; flex-direction: column;",
                nav {
                    aria_label: "Practice",
                    style: "display: flex; flex-direction: column; flex: 1;",
                    for (route, name, caption) in practice_menu() {
                        Link {
                            to: route,
                            onclick: move |_| menu_open.set(false),
                            class: "menu-item",
                            style: "display: block; padding: 14px 20px; text-decoration: none; color: #072A40;",
                            span { class: "menu-item-name", style: "display: block; font-size: 1.1rem; font-weight: 600;", "{name}" }
                            span { class: "menu-item-caption", style: "display: block; font-size: 0.85rem; color: #555; margin-top: 2px;", "{caption}" }
                        }
                    }
                    // The experts' and the admin's pages (src/experts.rs),
                    // in the left menu with the other views; never during a
                    // learner session.
                    if !locked {
                        Link {
                            to: Route::Experts {},
                            onclick: move |_| menu_open.set(false),
                            class: "menu-item menu-experts",
                            style: "display: block; padding: 14px 20px; text-decoration: none; color: #072A40; border-top: 1px solid #DDD;",
                            span { class: "menu-item-name", style: "display: block; font-size: 1.1rem; font-weight: 600;", "Experts" }
                            span { class: "menu-item-caption", style: "display: block; font-size: 0.85rem; color: #555; margin-top: 2px;", "For Blue Eel's domain experts and its admin" }
                        }
                    }
                    // The experts' and the admin's pages (src/experts.rs), in
                    // the left menu with the other views; never during a
                    // learner session.
                    if !locked {
                        Link {
                            to: Route::Experts {},
                            onclick: move |_| menu_open.set(false),
                            class: "menu-item menu-experts",
                            style: "display: block; padding: 14px 20px; text-decoration: none; color: #072A40; border-top: 1px solid #DDD;",
                            span { class: "menu-item-name", style: "display: block; font-size: 1.1rem; font-weight: 600;", "Experts" }
                            span { class: "menu-item-caption", style: "display: block; font-size: 0.85rem; color: #555; margin-top: 2px;", "For Blue Eel's domain experts and its admin" }
                        }
                    }
                    div {
                        class: "menu-footer",
                        style: "margin-top: auto; padding: 14px 20px; display: flex; justify-content: space-between; font-size: 0.85rem; color: #555;",
                        span { "v{VERSION}" }
                        span { "© 2020" }
                    }
                }
                }
            }

            if settings_open() && !locked {
                SettingsPanel { on_close: move |()| close_settings() }
            }

            SessionBar {}

            // A domain expert's setup link (src/setup.rs), if the address has one.
            if !locked {
                SetupPrompt {}
            }

            // Page content
            main {
                class: "app-main",
                style: "padding: 16px;",
                Outlet::<Route> {}
            }
        }
    }
}

/// Gives focus back to a header button once its drawer has closed.
fn refocus(button: Signal<Option<Rc<MountedData>>>) {
    if let Some(button) = button() {
        spawn(async move {
            let _ = button.set_focus(true).await;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_opens_each_level() {
        let routes: Vec<Route> = practice_menu().into_iter().map(|(r, _, _)| r).collect();
        assert_eq!(
            routes,
            vec![Route::Letter {}, Route::Word {}, Route::Capital {}]
        );
    }

    #[test]
    fn an_unknown_address_opens_the_wrong_page_screen() {
        for address in ["/nope", "/letters", "/letter/b", "/tracing"] {
            let route: Route = address.parse().expect("every address has a route");
            assert!(
                matches!(route, Route::NotFound { .. }),
                "{address} gave {route:?}"
            );
        }
        let known: Route = "/letter".parse().expect("/letter has a route");
        assert_eq!(known, Route::Letter {});
    }
}
