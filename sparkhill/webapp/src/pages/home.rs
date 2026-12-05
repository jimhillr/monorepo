use crate::Route;
use crate::SettingsSaved;
use crate::components::page_head::{self, PageHead};
use crate::place::{self, Place};
use crate::progress;
use crate::settings::{self, Settings};
use dioxus::document::eval;
use dioxus::prelude::*;

/// Home page - matches blue.eel.education's opening screen. The learner's
/// name, the sequence and the technique are in the settings panel
/// (`components/settings_panel.rs`), as on the live app.
#[component]
pub fn Home() -> Element {
    // Begin opens the level the current learner reached (`place.rs`),
    // or the letters for a new learner, read again whenever the settings
    // panel saves a new learner.
    let saved_settings = use_context::<SettingsSaved>().0;
    let mut begin = use_signal(|| Route::Letter {});
    let _ = use_resource(move || async move {
        let _ = saved_settings();
        let chosen = Settings::parse(
            &eval(&settings::load_js())
                .join::<String>()
                .await
                .unwrap_or_default(),
        );
        let saved = eval(&progress::load_js(&place::key(&settings::learner(&chosen))))
            .join::<String>()
            .await
            .unwrap_or_default();
        begin.set(Place::parse(&saved).map_or(Route::Letter {}, |place| place.route()));
    });
    rsx! {
        PageHead { head: page_head::HOME }
        div {
            class: "page",
            style: "display: flex; flex-direction: column; align-items: center; justify-content: center; min-height: 80vh; gap: 24px;",

            h1 {
                class: "text-primary",
                style: "font-size: 3rem; color: #178CA4; margin: 0;",
                "Blue Eel"
            }
            h2 {
                class: "text-primary",
                style: "font-size: 1.8rem; color: #178CA4; margin: 0; font-weight: 400;",
                "Writing made simple!"
            }
            Link {
                to: begin(),
                class: "btn-begin",
                style: "background-color: #0E7A80; color: white; padding: 14px 40px; border-radius: 8px; font-size: 1.2rem; text-decoration: none; border: none; cursor: pointer;",
                "Begin"
            }
        }
    }
}
