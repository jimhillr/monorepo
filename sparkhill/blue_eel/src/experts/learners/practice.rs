//! What a held grant kept of a learner's practice, shown after **Open**
//! (sparkhill decision 0006 item 5): the progress table when the grant
//! carries `progress`, the newest drawings when it carries `drawings`.
//! Only what was practiced in the guardian's learner sessions, and in the
//! educator's own, since the grant went live. [`PracticeView`] only renders what it is given, so
//! the SSR tests check it natively.

use dioxus::prelude::*;

use super::drawing::drawing;
use super::wire::{Practice, SharedTracing};
use crate::experts::feedback::date;
use crate::grants::wire::{Held, Scope};

/// `held`'s practice, as the grant kept it.
#[component]
pub fn PracticeView(held: Held, practice: Practice) -> Element {
    let progress = held.scopes.contains(&Scope::Progress);
    let drawings = held.scopes.contains(&Scope::Drawings);
    let nickname = held.nickname.clone();
    let sessions = if held.scopes.contains(&Scope::Sessions) {
        "their guardian's learner sessions and in yours"
    } else {
        "their guardian's learner sessions"
    };
    rsx! {
        section { class: "manage-card held-practice", "aria-labelledby": "practice-title",
            h3 { id: "practice-title", "{nickname}'s practice" }
            p { class: "manage-note",
                "What {nickname} practiced in {sessions} since the share started, and nothing from before."
            }
            if progress {
                if practice.letters.is_empty() {
                    p { class: "learners-quiet", "Nothing practiced since the share started." }
                } else {
                    table { class: "learner-letters",
                        caption { class: "learners-quiet", "Tries and passes on each letter or word, last practiced first." }
                        thead {
                            tr {
                                th { scope: "col", "Letter or word" }
                                th { scope: "col", "Tries" }
                                th { scope: "col", "Passed" }
                                th { scope: "col", "Last practiced" }
                            }
                        }
                        tbody {
                            for row in practice.letters {
                                tr { key: "{row.expression}",
                                    th { scope: "row", "{row.expression}" }
                                    td { "{row.tries}" }
                                    td { "{row.passes}" }
                                    td { "{date::day(row.last_at)}" }
                                }
                            }
                        }
                    }
                }
            }
            if drawings {
                h4 { "Newest drawings" }
                if practice.drawings.is_empty() {
                    p { class: "learners-quiet", "No drawings since the share started." }
                } else {
                    ul { class: "learner-drawings",
                        for (i, tracing) in practice.drawings.into_iter().enumerate() {
                            DrawingView { key: "{i}", tracing }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DrawingView(tracing: SharedTracing) -> Element {
    let d = drawing(&tracing.recording);
    let verdict = if tracing.passed {
        "passed"
    } else {
        "not passed"
    };
    rsx! {
        li { class: "learner-drawing",
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                view_box: "{d.view_box}",
                role: "img",
                "aria-label": "{tracing.expression}, {verdict}",
                for (i, y) in d.lines.iter().enumerate() {
                    line {
                        key: "l{i}",
                        x1: "{d.x_from}", x2: "{d.x_to}", y1: "{y}", y2: "{y}",
                        class: "learner-guide",
                    }
                }
                for (i, points) in d.strokes.iter().enumerate() {
                    polyline { key: "s{i}", points: "{points}", class: "learner-stroke" }
                }
            }
            p { class: "learners-quiet",
                "{tracing.expression} · {verdict} · {date::day(tracing.at)} · {tracing.lettering}"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grants::wire::Kind;

    fn practice() -> Practice {
        #[derive(serde::Deserialize)]
        struct Wire {
            letters: Vec<super::super::wire::LetterProgress>,
            drawings: Vec<SharedTracing>,
        }
        let wire: Wire = serde_json::from_str(include_str!(
            "../../../../blue_eel_manage_worker/tests/progress-wire.json"
        ))
        .unwrap_or_else(|e| panic!("{e}"));
        Practice {
            letters: wire.letters,
            drawings: wire.drawings,
        }
    }

    fn held(scopes: Vec<Scope>) -> Held {
        Held {
            learner: "l1".into(),
            id: "g1".into(),
            nickname: "Robin".into(),
            avatar: "otter".into(),
            kind: Kind::Expert,
            scopes,
            expires_at: 1_798_243_200,
            waiting_for_form: false,
            paused: false,
        }
    }

    fn render(held: Held, practice: Practice) -> String {
        let mut dom =
            VirtualDom::new_with_props(PracticeView, PracticeViewProps { held, practice });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom).replace("&#39;", "'")
    }

    #[test]
    fn the_progress_table_and_the_drawings_show_what_the_grant_carries() {
        let html = render(held(vec![Scope::Progress, Scope::Drawings]), practice());
        assert!(html.contains("Robin's practice"), "{html}");
        assert!(html.contains("since the share started, and nothing from before"));
        assert!(
            html.contains(r#"<th scope="row">cat</th><td>2</td><td>1</td>"#),
            "{html}"
        );
        assert!(html.contains(r#"aria-label="a, passed""#));
        assert_eq!(html.matches("<polyline").count(), 1);
        // Progress only: no drawings, not even the heading.
        let html = render(held(vec![Scope::Progress]), practice());
        assert!(html.contains("<table"));
        assert!(!html.contains("Newest drawings") && !html.contains("<svg"));
    }

    #[test]
    fn nothing_yet_says_so() {
        let html = render(
            held(vec![Scope::Progress, Scope::Drawings]),
            Practice::default(),
        );
        assert!(html.contains("Nothing practiced since the share started."));
        assert!(html.contains("No drawings since the share started."));
    }
}
