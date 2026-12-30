//! Threats (BEAR-030): the team's rivals in one list, the biggest threat
//! first, from the file the deploy writes for each team
//! (`bear_down threats --site`, `/threats/<team>.json`). The file and every
//! word are `bear_down_core::threats`, shared with
//! `cli/src/places/threats.rs`, which writes the same section into
//! `threats.html` in the same markup.
//!
//! The list is an estimate, and says so before its first number, in the
//! file's own words. A fan who disagrees with the order can say why
//! ("Disagree? Tell us why", the shared feedback form).
//!
//! The bar is an SVG, whose widths are attributes: the page's CSP allows no
//! inline style.

use bear_down_core::kickoff;
use bear_down_core::threats::{self as words, File, List, Row, State};
use dioxus::prelude::*;
use feedback_dioxus::{Asking, FeedbackForm};

use crate::data::Rooting;
use crate::proven_picks::Answer;
use crate::{feedback, schedule_words, week_ahead};

/// Fetches `team`'s file. Until a deploy writes it there is none.
async fn load(team: String) -> Result<File, String> {
    File::parse(&crate::fetch_text(&words::file_path(&team)).await?)
}

/// The pill Schedule shows on the game `id` of `rooting`'s week, while it
/// is still to come at `now`: the calculator's answer, or else the rules'
/// side before the odds' own, at the page's "doesn't matter" `line`.
pub fn pick(rooting: &Rooting, id: &str, line: f64, now: f64) -> Option<String> {
    let game = rooting.games.iter().find(|game| game.id == id)?;
    let status = kickoff::status(&game.gameday, game.gametime.as_deref(), now);
    if status != kickoff::Status::Upcoming {
        return None;
    }
    let answer: Option<Answer> = rooting.answer(game);
    let (label, _) = match answer {
        Some(answer) => schedule_words::proven(&answer, &rooting.team),
        None => week_ahead::matters_label(
            game,
            line,
            rooting
                .by_rules(&game.id)
                .map(|help| help.root_for.as_str()),
            rooting.no_side(game).filter(|_| !rooting.own(game)),
        ),
    };
    Some(label)
}

/// The Threats place for `rooting`'s team: its file, loaded here.
#[component]
pub fn Threats(
    /// The guide of the week being played, for the pick on a rival's game.
    rooting: Rooting,
    /// The page's "doesn't matter" line for this browser's A/B arm.
    line: f64,
    /// When the app drew this, in ms since the epoch.
    now: f64,
) -> Element {
    let team = rooting.team.clone();
    let mut asked = use_signal(|| team.clone());
    if *asked.peek() != team {
        asked.set(team.clone());
    }
    let file = use_resource(move || load(asked()));
    // Threats as `threats.html` drew it before the app ran (`bear_down
    // page`) goes once the file has loaded, or failed to, so the list
    // doesn't move in under the fan.
    use_effect(move || {
        if file.read().is_some() {
            crate::remove_prerender();
        }
    });
    let file = file.read().clone();
    rsx! {
        ThreatsView { rooting, file, line, now }
    }
}

/// Threats for the file as loaded: `None` while it loads, an error when it
/// couldn't be.
#[component]
pub fn ThreatsView(
    rooting: Rooting,
    file: Option<Result<File, String>>,
    line: f64,
    now: f64,
) -> Element {
    let team = rooting.team.clone();
    // Another team's file, while the fan's own loads, is no list.
    let state = file.map(|file| file.map(|file| (file.team == team).then_some(file)));
    rsx! {
        section { class: "threats", id: "threats", aria_labelledby: "threats-title",
            h2 { id: "threats-title", "{words::heading(&team)}" }
            p { class: "explain", "{words::lead(&team)}" }
            match state {
                None | Some(Ok(None)) => rsx! { p { class: "status", "{words::LOADING}" } },
                Some(Err(e)) => rsx! { p { class: "status error", "{words::NOT_LOADED} {e}" } },
                Some(Ok(Some(file))) => match file.state {
                    State::Unavailable => rsx! { p { class: "status", "{words::UNAVAILABLE}" } },
                    State::Over => rsx! { p { class: "status", "{words::OVER}" } },
                    State::Early { opens_after_week } => rsx! {
                        p { class: "status", "{words::early(opens_after_week)}" }
                    },
                    State::Open(list) => {
                        let built = words::built_line(list.week, &kickoff::moment_label(&file.built_at));
                        rsx! {
                            Open { rooting: rooting.clone(), list, line, now }
                            p { class: "week-source privacy", "{built}" }
                        }
                    }
                },
            }
        }
    }
}

/// The list itself, with what it rests on first.
#[component]
fn Open(rooting: Rooting, list: List, line: f64, now: f64) -> Element {
    let team = rooting.team.clone();
    let listed: Vec<Row> = list.listed().into_iter().cloned().collect();
    let most = list.most();
    let rest = words::rest(list.rows.len() - listed.len());
    let plays = list
        .plays
        .clone()
        .filter(|rival| !listed.iter().any(|row| row.rival == *rival))
        .map(|rival| words::plays_note(&team, &rival));
    let rows = listed.into_iter().map(|row| {
        let game_line = match &row.game {
            Some(game) => Some(words::game_line(
                game,
                pick(&rooting, &game.id, line, now).as_deref(),
            )),
            None => {
                (list.plays.as_deref() == Some(row.rival.as_str())).then(|| words::plays_us(&team))
            }
        };
        (row, game_line)
    });
    rsx! {
        p { class: "threat-estimate", role: "note", "{list.basis}" }
        if most <= 0.0 || list.listed().is_empty() {
            p { class: "status", "{words::none_listed(&team)}" }
        } else {
            ul { class: "threat-key", aria_label: "{words::KEY_LABEL}",
                for (kind, class) in words::KINDS.iter().zip(words::KIND_CLASSES) {
                    li { key: "{class}", class: "{class}", "{kind}" }
                }
            }
            ol { class: "threat-list",
                for (row, game_line) in rows {
                    Rival { key: "{row.rival}", team: team.clone(), row, most, game_line }
                }
            }
        }
        if let Some(rest) = rest {
            p { class: "threat-rest", "{rest}" }
        }
        if let Some(note) = plays {
            p { class: "threat-rest", "{note}" }
        }
        p { class: "threat-why", "{words::NOT_A_PICK}" }
        Disagree { team: team.clone(), item: list.item(&team), shown: list.shown() }
    }
}

/// One rival: its name, bar and total, its game, and the numbers behind a
/// tap.
#[component]
fn Rival(team: String, row: Row, most: f64, game_line: Option<String>) -> Element {
    let mut x = 0.0;
    let parts: Vec<(&str, String, String)> = row
        .bar(most)
        .into_iter()
        .zip(words::KIND_CLASSES)
        .filter(|(width, _)| *width > 0.0)
        .map(|(width, class)| {
            let at = format!("{x:.2}");
            x += width;
            (class, at, format!("{width:.2}"))
        })
        .collect();
    rsx! {
        li { class: "threat", "data-rival": "{row.rival}",
            details {
                summary {
                    span { class: "threat-name", "{crate::teams::nickname(&row.rival)}" }
                    svg {
                        class: "threat-bar",
                        view_box: "0 0 100 8",
                        preserve_aspect_ratio: "none",
                        "aria-hidden": "true",
                        "focusable": "false",
                        for (class, at, width) in parts {
                            rect { key: "{class}", class: "{class}", x: "{at}", y: "0", width: "{width}", height: "8" }
                        }
                    }
                    span { class: "ds-num threat-total",
                        "{words::points(row.total())}"
                        span { class: "sr-only", " points" }
                    }
                    if let Some(line) = game_line {
                        span { class: "threat-game", "{line}" }
                    }
                }
                div { class: "threat-more",
                    p { "{words::sentence(&team, &row)}" }
                    table { class: "threat-numbers",
                        tbody {
                            for (kind, part) in words::KINDS.iter().zip(row.kinds()) {
                                tr { key: "{kind}",
                                    th { scope: "row", "{kind}" }
                                    td { class: "ds-num", "{words::points_exact(part)}" }
                                }
                            }
                            if let Some(game) = &row.game {
                                tr {
                                    th { scope: "row", "{words::THIS_WEEK}" }
                                    td { class: "ds-num", "{words::points_exact(game.part)}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// "Disagree? Tell us why" under the list (BEAR-010's form): which rival
/// is too high or too low, and why. It sends the team, the week and the
/// order the list showed as codes, with what the fan writes, only when
/// they tap Send, so it is offered under Do Not Track too.
#[component]
fn Disagree(team: String, item: String, shown: String) -> Element {
    let mut open = use_signal(|| false);
    let label = words::disagree_label(&team);
    if !open() {
        return rsx! {
            div { class: "disagree", role: "group", aria_label: "{label}",
                button {
                    r#type: "button",
                    class: "disagree-button",
                    aria_expanded: "false",
                    onclick: move |_| open.set(true),
                    "{words::DISAGREE_BUTTON}"
                }
            }
        };
    }
    if !feedback::takes_feedback(&crate::page_host()) {
        return rsx! {
            div { class: "disagree open", role: "group", aria_label: "{label}",
                p { role: "status", "{crate::disagree_text::ELSEWHERE}" }
            }
        };
    }
    let asking = Asking {
        id: "disagree-threats".to_string(),
        title: words::DISAGREE_TITLE.to_string(),
        intro: words::DISAGREE_INTRO.to_string(),
        note: words::DISAGREE_PROMPT.to_string(),
        note_required: true,
        rating: false,
    };
    rsx! {
        div { class: "disagree open", role: "group", aria_label: "{label}",
            p { class: "disagree-shown", "{words::disagree_shown(&team)}" }
            FeedbackForm {
                product: feedback::threats_product(),
                about: feedback::threats_about(&item, &shown),
                asking,
                on_close: move |()| open.set(false),
            }
            p { class: "privacy",
                "{crate::PRIVACY_LINE} "
                a { href: crate::privacy_href(&team), "Privacy" }
            }
        }
    }
}
