//! The Letters page (plan section 4, item 1): the chosen lettering
//! version's alphabet, and one letter at a time drawn stroke by stroke
//! beside the same letter in the other versions, with every version's
//! change log. Everything comes from `sparkhill_tracing`, bundled when the
//! app is built, so each version shows exactly the shapes it names.

use crate::components::icon::Icon;
use design_system_icons::IconName;
use dioxus::prelude::*;
use sparkhill_tracing::letters::{LetterSet, Letters};

use crate::experts::feedback::{LetterNotes, Notes, open_count};
use crate::experts::glyph::Glyph;

/// The alphabet in the order the contact sheets use: small letters, then
/// capitals.
#[must_use]
pub fn alphabet() -> Vec<char> {
    ('a'..='z').chain('A'..='Z').collect()
}

/// What a screen reader hears for `c`: "small a" or "capital A".
#[must_use]
pub fn spoken(c: char) -> String {
    if c.is_uppercase() {
        format!("capital {c}")
    } else {
        format!("small {c}")
    }
}

/// The versions, newest first, as the experts read them: number and name,
/// date, and what changed.
#[must_use]
pub fn change_log() -> Vec<(String, String, String)> {
    LetterSet::ALL
        .iter()
        .rev()
        .filter_map(|set| {
            let lettering = set.lettering()?;
            Some((
                set.version(),
                lettering.date.clone(),
                lettering.what.clone(),
            ))
        })
        .collect()
}

/// Picks a lettering version and whether its letters are aligned to the
/// guide lines; shared with the Contact sheets page.
#[component]
pub fn VersionPicker(letters: Signal<Letters>) -> Element {
    let current = letters();
    rsx! {
        div { class: "manage-filters", role: "group", "aria-label": "Lettering version",
            for set in LetterSet::ALL {
                button {
                    class: "manage-filter",
                    "aria-pressed": "{current.set == set}",
                    onclick: move |_| letters.write().set = set,
                    "{set.label()}"
                }
            }
            label { class: "manage-check",
                input {
                    r#type: "checkbox",
                    checked: current.aligned,
                    onchange: move |e| letters.write().aligned = e.checked(),
                }
                "Aligned to the guide lines"
            }
        }
    }
}

/// The whole Letters page.
#[component]
pub fn LettersPage(letters: Signal<Letters>) -> Element {
    let mut open = use_signal(|| None::<char>);
    let current = letters();
    // The grid's counts, once the notes are loaded (none on SSR tests
    // without a Workspace).
    let notes = try_use_context::<Notes>().and_then(|n| n.loaded());
    let key = current.set.as_str();
    let what = current
        .set
        .lettering()
        .map(|l| format!("Made {}. {}", l.date, l.what))
        .unwrap_or_default();
    rsx! {
        h1 { "Letters" }
        p { class: "manage-lead",
            "Every letter Blue Eel can show, drawn from the same files Blue Eel draws them from. Open a letter to leave a note on it: a note names the lettering version, so it always means the same shapes."
        }
        VersionPicker { letters }
        p { class: "manage-version",
            strong { "Lettering version {current.version()}. " }
            "{what}"
        }
        match open() {
            Some(c) => rsx! { LetterDetail { letters: current, c, on_close: move |()| open.set(None) } },
            None => rsx! {
                ul { class: "letter-grid", "aria-label": "Letters in {current.version()}",
                    for c in alphabet() {
                        li { key: "{c}",
                            button {
                                class: "letter-tile",
                                onclick: move |_| open.set(Some(c)),
                                Glyph { letters: current, c, label: spoken(c) }
                                span { class: "letter-tile-name", "{c}" }
                                if let Some(n) = notes.as_ref().map(|p| open_count(p, key, c)).filter(|n| *n > 0) {
                                    span { class: "letter-tile-notes",
                                        if n == 1 { "1 open note" } else { "{n} open notes" }
                                    }
                                }
                            }
                        }
                    }
                }
            },
        }
        ChangeLog {}
    }
}

/// One letter: drawn stroke by stroke with its order and direction, and
/// beside it the same letter in every other version.
#[component]
fn LetterDetail(letters: Letters, c: char, on_close: EventHandler<()>) -> Element {
    // A new key remounts the drawing, which plays it again.
    let mut plays = use_signal(|| 0_u32);
    // The notes come from the Workspace; a test may draw the page alone.
    let with_notes = try_use_context::<Notes>().is_some();
    let strokes = sparkhill_tracing::letters::letter(letters, c).map_or(0, |l| l.strokes.len());
    let others: Vec<Letters> = LetterSet::ALL
        .into_iter()
        .filter(|set| *set != letters.set)
        .map(|set| Letters {
            set,
            aligned: letters.aligned,
        })
        .collect();
    let strokes_words = if strokes == 1 {
        "1 stroke".to_string()
    } else {
        format!("{strokes} strokes")
    };
    rsx! {
        section { class: "letter-detail", "aria-label": "The letter {c}",
            button { class: "manage-link-button", onclick: move |_| on_close.call(()),
                Icon { name: IconName::ArrowLeft }
                "All letters"
            }
            h2 { "{c} in {letters.version()}" }
            p {
                "{strokes_words}. Each starts at its green dot and number and ends at its arrow, in the order and direction Blue Eel shows a learner."
            }
            div { class: "letter-stage", key: "{plays}",
                Glyph {
                    letters,
                    c,
                    marked: true,
                    animate: true,
                    label: format!("{}, {}, drawn stroke by stroke", spoken(c), letters.version()),
                }
            }
            button { class: "manage-button", onclick: move |_| plays += 1, "Draw it again" }
            h3 { "In the other versions" }
            ul { class: "letter-compare",
                for other in others {
                    li { key: "{other.version()}",
                        Glyph {
                            letters: other,
                            c,
                            marked: true,
                            label: format!("{}, {}", spoken(c), other.version()),
                        }
                        span { "{other.version()}" }
                    }
                }
            }
            if with_notes {
                LetterNotes { letters, c }
            }
        }
    }
}

/// Every lettering version, newest first.
#[component]
fn ChangeLog() -> Element {
    rsx! {
        section { class: "change-log", "aria-labelledby": "change-log",
            h2 { id: "change-log", "Lettering versions" }
            p { "A version never changes once made; new shapes are a new version." }
            dl {
                for (version, date, what) in change_log() {
                    dt { key: "{version}", "{version}, {date}" }
                    dd { "{what}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_alphabet_is_52_letters_small_first() {
        let all = alphabet();
        assert_eq!(all.len(), 52);
        assert_eq!(all.first(), Some(&'a'));
        assert_eq!(all.get(26), Some(&'A'));
    }

    #[test]
    fn letters_are_spoken_by_case() {
        assert_eq!(spoken('a'), "small a");
        assert_eq!(spoken('Q'), "capital Q");
    }

    #[test]
    fn the_change_log_lists_every_version_newest_first() {
        let log = change_log();
        assert_eq!(log.len(), LetterSet::ALL.len());
        assert_eq!(log[0].0, LetterSet::LATEST.version());
        assert!(
            log.iter()
                .all(|(_, date, what)| !date.is_empty() && !what.is_empty())
        );
    }

    #[component]
    fn Detail() -> Element {
        rsx! { LetterDetail { letters: Letters::default(), c: 'a', on_close: |()| {} } }
    }

    #[test]
    fn the_way_back_uses_the_jimhillr_arrow_not_a_unicode_one() {
        let mut dom = VirtualDom::new(Detail);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("ds-icon ds-icon-arrow-left"), "{html}");
        assert!(html.contains("All letters"), "{html}");
        assert!(!html.contains('\u{2190}'), "{html}");
    }
}
