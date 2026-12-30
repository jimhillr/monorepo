//! Threats (BEAR-030) as the app first draws it, for `threats.html`: the
//! team's rivals in one list, the biggest threat first, from the team's
//! file (`bear_down threats --site`). The words and the file are
//! `bear_down_core::threats`, shared with `web/src/threats.rs`; only the
//! markup is here, and it mirrors the app's. `web/tests/prerender.spec.ts`
//! checks that the app's list lands where this was and reads the same.
//!
//! The bar is an SVG, whose widths are attributes: the page's CSP allows no
//! inline style.

use std::fmt::Write as _;

use bear_down_core::kickoff;
use bear_down_core::names::nickname;
use bear_down_core::threats::{self as words, File, List, Row, State};

use super::schedule;
use crate::prerender::{escape, now_ms};
use crate::rooting::Guide;

/// The place's section. `file` is the guide's team's, or `None` when the
/// deploy wrote none.
pub fn body(guide: &Guide, file: Option<&File>) -> String {
    let team = guide.team.as_str();
    let mut html = format!(
        "<section class=\"threats\" id=\"threats\" aria-labelledby=\"threats-title\"><h2 id=\"threats-title\">{}</h2><p class=\"explain\">{}</p>",
        escape(&words::heading(team)),
        escape(&words::lead(team)),
    );
    let status = |text: &str| format!("<p class=\"status\">{}</p>", escape(text));
    match file
        .filter(|file| file.team == team)
        .map(|file| &file.state)
    {
        None | Some(State::Unavailable) => html += &status(words::UNAVAILABLE),
        Some(State::Over) => html += &status(words::OVER),
        Some(State::Early { opens_after_week }) => {
            html += &status(&words::early(*opens_after_week));
        }
        Some(State::Open(list)) => {
            html += &open(guide, list);
            let _ = write!(
                html,
                "<p class=\"week-source privacy\">{}</p>",
                escape(&words::built_line(
                    list.week,
                    &kickoff::moment_label(file.map_or("", |file| &file.built_at))
                ))
            );
        }
    }
    html += "</section>\n";
    html
}

/// The list itself, with what it rests on first.
fn open(guide: &Guide, list: &List) -> String {
    let team = guide.team.as_str();
    let mut html = format!(
        "<p class=\"threat-estimate\" role=\"note\">{}</p>",
        escape(&list.basis)
    );
    let listed = list.listed();
    if listed.is_empty() {
        let _ = write!(
            html,
            "<p class=\"status\">{}</p>",
            escape(&words::none_listed(team))
        );
    } else {
        let _ = write!(
            html,
            "<ul class=\"threat-key\" aria-label=\"{}\">",
            words::KEY_LABEL
        );
        for (kind, class) in words::KINDS.iter().zip(words::KIND_CLASSES) {
            let _ = write!(html, "<li class=\"{class}\">{kind}</li>");
        }
        html += "</ul><ol class=\"threat-list\">";
        let most = list.most();
        for row in &listed {
            html += &rival(guide, list, row, most);
        }
        html += "</ol>";
    }
    if let Some(rest) = words::rest(list.rows.len() - listed.len()) {
        let _ = write!(html, "<p class=\"threat-rest\">{}</p>", escape(&rest));
    }
    if let Some(rival) = list
        .plays
        .as_deref()
        .filter(|rival| !listed.iter().any(|row| row.rival == *rival))
    {
        let _ = write!(
            html,
            "<p class=\"threat-rest\">{}</p>",
            escape(&words::plays_note(team, rival))
        );
    }
    let _ = write!(
        html,
        "<p class=\"threat-why\">{}</p><div class=\"disagree\" role=\"group\" aria-label=\"{}\"><button type=\"button\" class=\"disagree-button\" aria-expanded=\"false\" disabled>{}</button></div>",
        escape(words::NOT_A_PICK),
        escape(&words::disagree_label(team)),
        words::DISAGREE_BUTTON,
    );
    html
}

/// The line under a rival's name: its game of the week with Schedule's
/// pick on it while the game is still to come, or that it plays the team.
fn game_line(guide: &Guide, list: &List, row: &Row) -> Option<String> {
    let Some(game) = &row.game else {
        return (list.plays.as_deref() == Some(row.rival.as_str()))
            .then(|| words::plays_us(&guide.team));
    };
    let now = now_ms(guide);
    let pick = guide
        .games
        .iter()
        .find(|entry| entry.id == game.id)
        .filter(|entry| {
            kickoff::status(&entry.gameday, entry.gametime.as_deref(), now)
                == kickoff::Status::Upcoming
        })
        .map(|entry| schedule::pick(guide, entry).0);
    Some(words::game_line(game, pick.as_deref()))
}

/// One rival: its name, bar and total, its game, and the numbers behind a
/// tap. Closed, as the app draws it.
fn rival(guide: &Guide, list: &List, row: &Row, most: f64) -> String {
    let mut html = format!(
        "<li class=\"threat\" data-rival=\"{}\"><details><summary><span class=\"threat-name\">{}</span>{}<span class=\"ds-num threat-total\">{}<span class=\"sr-only\"> points</span></span>",
        escape(&row.rival),
        escape(nickname(&row.rival)),
        bar(row, most),
        words::points(row.total()),
    );
    if let Some(line) = game_line(guide, list, row) {
        let _ = write!(html, "<span class=\"threat-game\">{}</span>", escape(&line));
    }
    let _ = write!(
        html,
        "</summary><div class=\"threat-more\"><p>{}</p><table class=\"threat-numbers\"><tbody>",
        escape(&words::sentence(&guide.team, row))
    );
    for (kind, part) in words::KINDS.iter().zip(row.kinds()) {
        let _ = write!(
            html,
            "<tr><th scope=\"row\">{kind}</th><td class=\"ds-num\">{}</td></tr>",
            words::points_exact(part)
        );
    }
    if let Some(game) = &row.game {
        let _ = write!(
            html,
            "<tr><th scope=\"row\">{}</th><td class=\"ds-num\">{}</td></tr>",
            words::THIS_WEEK,
            words::points_exact(game.part)
        );
    }
    html += "</tbody></table></div></details></li>";
    html
}

/// The bar in three parts, each as wide as its share of the list's biggest
/// row.
pub fn bar(row: &Row, most: f64) -> String {
    let mut html = String::from(
        "<svg class=\"threat-bar\" viewBox=\"0 0 100 8\" preserveAspectRatio=\"none\" aria-hidden=\"true\" focusable=\"false\">",
    );
    let mut x = 0.0;
    for (width, class) in row.bar(most).into_iter().zip(words::KIND_CLASSES) {
        if width > 0.0 {
            let _ = write!(
                html,
                "<rect class=\"{class}\" x=\"{x:.2}\" y=\"0\" width=\"{width:.2}\" height=\"8\"/>"
            );
            x += width;
        }
    }
    html += "</svg>";
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guide() -> Guide {
        serde_json::from_str(include_str!("../../../web/public/rooting.json"))
            .unwrap_or_else(|error| panic!("the sample guide should parse: {error}"))
    }

    fn file() -> File {
        File::parse(include_str!("../../../web/tests/fixtures/threats-chi.json"))
            .unwrap_or_else(|error| panic!("{error}"))
    }

    /// BEAR-030: one list, biggest first, each row with its total, its bar
    /// in three parts and the numbers behind a tap, under the words that
    /// say it is an estimate.
    #[test]
    fn the_list_is_one_row_a_rival_biggest_first_under_the_estimate_words() {
        let (guide, file) = (guide(), file());
        let State::Open(list) = &file.state else {
            panic!("the fixture is an open list");
        };
        let html = body(&guide, Some(&file));
        assert!(html.contains("<h2 id=\"threats-title\">The Bears' biggest threats</h2>"));
        let estimate = html.find("An estimate, not a proof").unwrap_or(usize::MAX);
        let first_row = html.find("<li class=\"threat\"").unwrap_or(0);
        assert!(estimate < first_row, "the estimate words come first");
        let order: Vec<&str> = html
            .split("data-rival=\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .collect();
        assert_eq!(order.join("-"), list.shown());
        assert!(order.len() >= 2);
        let totals: Vec<f64> = list.listed().iter().map(|row| row.total()).collect();
        assert!(totals.windows(2).all(|pair| pair[0] >= pair[1]));
        assert_eq!(
            html.matches("<svg class=\"threat-bar\"").count(),
            order.len()
        );
        assert_eq!(
            html.matches("class=\"threat-numbers\"").count(),
            order.len()
        );
        assert!(html.contains(words::NOT_A_PICK));
        assert!(html.contains(">Disagree? Tell us why</button>"));
        // Nothing off the site, no betting line and no inline style.
        assert!(!html.contains("href=\"http"));
        assert!(!html.contains("style=\""));
        assert!(!html.to_lowercase().contains("betting"));
    }

    #[test]
    fn a_list_that_isnt_open_says_why_and_shows_no_rows() {
        let guide = guide();
        let with = |state| File { state, ..file() };
        for (state, says) in [
            (
                State::Early {
                    opens_after_week: 12,
                },
                "The list opens after week 12.",
            ),
            (State::Over, words::OVER),
            (State::Unavailable, words::UNAVAILABLE),
        ] {
            let html = body(&guide, Some(&with(state)));
            assert!(html.contains(says), "{html}");
            assert!(!html.contains("threat-list"));
            assert!(!html.contains("disagree"));
        }
        // No file, or another team's, is no list.
        assert!(body(&guide, None).contains(words::UNAVAILABLE));
        let other = File {
            team: "DET".to_string(),
            ..file()
        };
        assert!(body(&guide, Some(&other)).contains(words::UNAVAILABLE));
    }

    #[test]
    fn the_bars_parts_sit_side_by_side_and_never_pass_the_end() {
        let row = Row {
            rival: "MIN".to_string(),
            one_seed: 0.014,
            division: 0.009,
            wild_card: 0.001,
            game: None,
        };
        let html = bar(&row, 0.048);
        assert!(html.contains("<rect class=\"threat-seed\" x=\"0.00\" y=\"0\" width=\"29.17\""));
        assert!(
            html.contains("<rect class=\"threat-division\" x=\"29.17\" y=\"0\" width=\"18.75\"")
        );
        assert!(html.contains("<rect class=\"threat-wild\" x=\"47.92\" y=\"0\" width=\"2.08\""));
        assert_eq!(bar(&row, 0.0).matches("<rect").count(), 0);
    }
}
