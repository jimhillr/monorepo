use crate::look::{self, LOOK};
use crate::modes;
use crate::settings::{self, Settings};
use dioxus::document::eval;
use dioxus::prelude::*;

/// The experts' Look picker (`look.rs`), in the settings panel. Unlike the
/// other modes it applies and saves as soon as it changes, for the learner
/// the panel last saved, so an expert sees the design system under the
/// open panel and can switch back just as quickly.
#[component]
pub fn LookSelect() -> Element {
    let mut choice = use_signal(|| LOOK.default.to_string());
    let mut learner = use_signal(String::new);
    use_future(move || async move {
        let chosen = Settings::parse(
            &eval(&settings::load_js())
                .join::<String>()
                .await
                .unwrap_or_default(),
        );
        let who = settings::learner(&chosen);
        let saved = eval(&modes::load_choice_js(&LOOK, &who))
            .join::<String>()
            .await
            .unwrap_or_default();
        choice.set(modes::chosen(&LOOK, &saved).to_string());
        learner.set(who);
    });
    let pick = move |e: FormEvent| {
        let picked = modes::chosen(&LOOK, &e.value());
        choice.set(picked.to_string());
        eval(&modes::save_choice_js(&LOOK, &learner(), picked));
        eval(&look::apply_js(look::design_system_on(picked)));
    };
    rsx! {
        label {
            class: "mode-look",
            style: "display: flex; flex-direction: column; gap: 6px; color: #072A40; font-size: 1rem;",
            "{LOOK.name}"
            select {
                name: "{LOOK.key}",
                style: "font-size: 1.05rem; padding: 10px 12px; border: 2px solid #178CA4; border-radius: 8px; background: white; width: 100%; box-sizing: border-box;",
                onchange: pick,
                for (key, _) in LOOK.choices {
                    option {
                        value: *key,
                        selected: choice() == *key,
                        "{key}"
                    }
                }
            }
            span {
                style: "font-size: 0.85rem; color: #555;",
                "{LOOK.description} {modes::choice_description(&LOOK, &choice())}. For domain experts; kept on this device for this learner."
            }
        }
    }
}
