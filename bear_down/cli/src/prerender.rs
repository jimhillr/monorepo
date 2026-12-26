//! The guide as the web app first draws it, in plain HTML, for `index.html`
//! (WEB-201, WEB-306): the same masthead, scoreboard and game cards, with
//! the same classes, so the stylesheets `dx bundle` links in the head style
//! it at first paint and the app takes over without anything moving
//! (the 2026-12-13 load flicker fix). The app's controls are here but
//! disabled until it runs; with JavaScript off the guide still reads in
//! full.
//!
//! Keep it in step with `App`, `Guide` and `GameRow` in `web/src/main.rs`:
//! `web/tests/prerender.spec.ts` checks that the app's cards land where
//! these were.

use std::fmt::Write as _;

use bear_down_core::gameday::{self, Fixture, Header, Schedule};
use bear_down_core::names::{name, nickname};
use bear_down_core::nav::{self, Place};
use bear_down_core::words::costs_playoffs::TradeOff;
use bear_down_core::{Setting, Tier, cries, kickoff, lean_line};
use design_system_icons::{IconName, svg};

use crate::clinch::{Goal, Help};
use crate::rooting::{GameEntry, Guide, SwingEntry};
use crate::settled;

/// The guide's page, inside `<div id="prerender">`.
pub fn render(guide: &Guide) -> String {
    let now = now_ms(guide);
    let mut body = String::from("<div class=\"guide\">\n<div class=\"guide-side\">\n");
    body += &scoreboard(guide, now);
    // Nothing to rank for a team that is out (settled.rs).
    if !settled::is_out(guide) {
        body += &goal_toggle(guide);
        let _ = writeln!(
            body,
            "<p class=\"explain\">Ranked by how much each game moves the {}' Super Bowl chance.</p>",
            escape(nickname(&guide.team))
        );
    }
    body += "</div>\n";
    body += "<h2 class=\"sr-only\">The week's games</h2>\n";
    body += &games(guide, now);
    body += &footer(guide);
    body += "</div>\n";
    body += "<noscript><p class=\"status\">Picking a team, the other rankings, the schedule and feedback need JavaScript.</p></noscript>\n";
    shell(guide, Place::Picks, &body)
}

/// The first stop for Tab, as the app's `SkipLink`. It goes to a spot of its
/// own just before `<main>`: until the app takes over, the app's own
/// `main#content` is in the page too, hidden.
const SKIP_LINK: &str = "<a class=\"skip-link\" href=\"#prerender-content\">Skip to content</a>\n";

/// One of the app's places as it first draws it, inside
/// `<div id="prerender">`: the masthead with `place` marked in the menu,
/// then `body` in `<main>`.
pub fn shell(guide: &Guide, place: Place, body: &str) -> String {
    let mut html = String::from("<div id=\"prerender\" class=\"prerender\">\n");
    html += SKIP_LINK;
    html += &masthead(guide, place);
    html += "<div id=\"prerender-content\" tabindex=\"-1\"></div>\n<main>\n";
    html += body;
    html += "</main>\n</div>\n";
    html
}

/// When the guide was built, the page's clock for anything that depends on
/// the time (the header, whether a game has been played).
pub fn now_ms(guide: &Guide) -> f64 {
    let at = &guide.generated_at;
    let day = at.get(..10).unwrap_or_default();
    let time = at.get(11..16);
    match (day.split('-').collect::<Vec<_>>().as_slice(), time) {
        ([y, m, d], Some(time)) => {
            let (Ok(y), Ok(m), Ok(d)) = (y.parse(), m.parse(), d.parse()) else {
                return f64::NAN;
            };
            let (h, min) = time.split_once(':').unwrap_or(("0", "0"));
            let minutes =
                h.parse::<f64>().unwrap_or(0.0) * 60.0 + min.parse::<f64>().unwrap_or(0.0);
            #[allow(clippy::cast_precision_loss)]
            let days = kickoff::days_from_civil(y, m, d) as f64;
            (days * 1440.0 + minutes) * 60_000.0
        }
        _ => f64::NAN,
    }
}

/// The masthead, its controls disabled until the app runs, with `place`
/// marked in the menu.
fn masthead(guide: &Guide, place: Place) -> String {
    let team = &guide.team;
    let nick = escape(nickname(team));
    let cry = cries::words(team);
    let wordmark = if cry.chars().count() > 16 {
        "ds-display brand-wordmark brand-wordmark-long"
    } else {
        "ds-display brand-wordmark"
    };
    format!(
        "<header class=\"ds-masthead\"><div class=\"masthead-inner\">\n\
<label class=\"team-picker\"><span class=\"team-picker-word\" aria-hidden=\"true\">Team</span><span class=\"team-monogram\" aria-hidden=\"true\">{abbr}</span><span class=\"team-picker-label\">Your team </span><select disabled>{options}</select></label>\n\
<h1 class=\"brand\"><span class=\"{wordmark}\">{cry}</span></h1>\n\
{menu}\n\
<div class=\"masthead-actions\">\
<button type=\"button\" class=\"team-star\" aria-pressed=\"false\" aria-label=\"Always open on the {nick}\" disabled>{star}</button>\
<button type=\"button\" class=\"ds-scheme-toggle\" disabled>{moon}Dark</button>\
</div>\n</div></header>\n",
        cry = escape(cry),
        abbr = escape(team),
        options = team_options(team),
        star = svg(IconName::Star, None),
        moon = svg(IconName::Moon, None),
        menu = nav::html(Some(place), Some(team)),
    )
}

/// Every team, as the app's picker lists them, so the disabled picker is
/// as wide as the app's.
fn team_options(team: &str) -> String {
    bear_down_core::names::ALL
        .iter()
        .fold(String::new(), |mut html, abbr| {
            let selected = if *abbr == team { " selected" } else { "" };
            let _ = write!(
                html,
                "<option value=\"{abbr}\"{selected}>{}</option>",
                escape(name(abbr))
            );
            html
        })
}

/// The header, the week, the record and the odds.
fn scoreboard(guide: &Guide, now: f64) -> String {
    let mut html = String::from("<section class=\"ds-hero bears\">\n");
    if let Some(header) = header(guide, now) {
        html += "<div class=\"banner\" role=\"status\">";
        let _ = write!(
            html,
            "<p class=\"banner-headline\">{}</p>",
            escape(&header.headline)
        );
        for line in &header.lines {
            let _ = write!(html, "<p class=\"banner-line\">{}</p>", escape(line));
        }
        if let Some(cry) = &header.cry {
            let _ = write!(html, "<p class=\"banner-cry\">{}</p>", escape(cry));
        }
        html += "</div>\n";
    }
    let record = &guide.focus.record;
    let record = if record.ties > 0 {
        format!("{}-{}-{}", record.wins, record.losses, record.ties)
    } else {
        format!("{}-{}", record.wins, record.losses)
    };
    let _ = writeln!(
        html,
        "<div class=\"hero-body\"><div class=\"hero-head\"><div><div class=\"week-row\"><p class=\"ds-eyebrow week\">{}</p></div><h2>{} <span class=\"ds-num record\">{record}</span></h2>{purpose}</div></div>",
        escape(&when(guide)),
        escape(name(&guide.team)),
        purpose = purpose(guide),
    );
    // What is certain first; the odds are estimates and come after it.
    if let Some(clinch) = &guide.clinch {
        html += &crate::clinch::html::section(clinch);
        html += "<h3 class=\"ds-eyebrow odds-head\">Our estimates</h3>";
    }
    let odds = &guide.focus.odds;
    html += "<dl class=\"odds\">";
    html += &stat("Win the Super Bowl", odds.champion);
    if !playoffs_clinched(guide) {
        html += &stat("Make the playoffs", odds.playoffs);
    }
    html += &stat("Reach the divisional round", odds.divisional_round);
    if bear_down_core::is_nfc_north(&guide.team) {
        html += &stat(
            "All four NFC North teams in the divisional round",
            guide.nfc_north_divisional,
        );
    }
    html += "</dl></div>\n</section>\n";
    html
}

/// Whether the guide's team is in the playoffs for certain, so its playoff
/// chance is no longer a question.
fn playoffs_clinched(guide: &Guide) -> bool {
    guide
        .clinch
        .as_ref()
        .is_some_and(|clinch| clinch.clinched(Goal::Playoffs))
}

/// What the page is for, unless there is nothing to pick: no games this
/// week, or a team that is out of the playoffs.
fn purpose(guide: &Guide) -> String {
    if crate::settled::is_out(guide) || guide.games.is_empty() {
        return String::new();
    }
    let line = bear_down_core::words::purpose(nickname(&guide.team));
    format!("<p class=\"purpose\">{}</p>", escape(&line))
}

/// The header the app shows at `now` (`bear_down_core::gameday`).
fn header(guide: &Guide, now: f64) -> Option<Header> {
    let week = guide.games.iter().map(|g| Fixture {
        id: &g.id,
        gameday: &g.gameday,
        gametime: g.gametime.as_deref(),
        home: &g.home,
        away: &g.away,
    });
    let rest = guide.watch.iter().flat_map(|w| {
        w.in_market.games.iter().map(|g| Fixture {
            id: &g.id,
            gameday: &g.gameday,
            gametime: g.gametime.as_deref(),
            home: &g.home,
            away: &g.away,
        })
    });
    let schedule = Schedule {
        team: &guide.team,
        games: week.chain(rest).collect(),
        banner: guide
            .banner
            .as_ref()
            .map(|b| (b.headline.as_str(), b.lines.as_slice())),
        latest_gameday: guide.latest_game.as_ref().map(|g| g.gameday.as_str()),
        nickname,
    };
    gameday::header(&schedule, now)
}

/// "Week 13, 2026 season", or the playoff round.
pub(crate) fn when(guide: &Guide) -> String {
    let round = match guide.round.as_deref() {
        Some("wild_card") => Some("Wild card round"),
        Some("divisional") => Some("Divisional round"),
        Some("conference") => Some("Conference championships"),
        Some("super_bowl") => Some("Super Bowl"),
        _ => None,
    };
    match (round, guide.week) {
        (Some(round), _) => format!("{round}, {} season", guide.season),
        (None, Some(week)) => format!("Week {week}, {} season", guide.season),
        (None, None) => format!("{} season", guide.season),
    }
}

fn stat(label: &str, value: f64) -> String {
    format!(
        "<div class=\"stat\"><dt>{label}</dt><dd class=\"ds-num ds-stat\">{}</dd></div>",
        percent(value)
    )
}

/// The goals the games can be ranked by; the Super Bowl one is shown.
fn goal_toggle(guide: &Guide) -> String {
    let nfc_north = bear_down_core::is_nfc_north(&guide.team);
    let (playoffs, north) = match guide.round.as_deref() {
        None => (!playoffs_clinched(guide), nfc_north),
        Some("wild_card") => (false, nfc_north),
        Some(_) => (false, false),
    };
    let mut html = String::from(
        "<div class=\"games-head\"><div class=\"ds-segmented toggle\" role=\"group\" aria-label=\"Rank games by\">",
    );
    let _ = write!(
        html,
        "<button class=\"active\" aria-pressed=\"true\" disabled>{} Super Bowl</button>",
        escape(nickname(&guide.team))
    );
    if playoffs {
        html += "<button aria-pressed=\"false\" disabled><span class=\"goal-full\">Make the playoffs</span><span class=\"goal-short\" aria-hidden=\"true\">Playoffs</span></button>";
    }
    if north {
        html += "<button aria-pressed=\"false\" disabled>NFC North</button>";
    }
    html += "</div></div>\n";
    html
}

/// The week's games, ranked by their swing on the Super Bowl chance.
fn games(guide: &Guide, now: f64) -> String {
    let nick = nickname(&guide.team);
    let mut html = String::from("<section class=\"games\">\n");
    if settled::is_out(guide) {
        html += &settled::body(guide, now);
    } else if guide.games.is_empty() {
        html += "<p class=\"status\">No games this week.</p>\n";
    } else {
        let ranked = ranked(&guide.games);
        let max_swing = ranked
            .iter()
            .map(|g| g.champion.swing.abs())
            .fold(0.0_f64, f64::max);
        // The picks, then the rest folded into one closed line each, as
        // the app's `Guide` does (decision 0021, part 3).
        // Each list ranks its own games, biggest swing first.
        let (mut picks, mut quiet, mut played) = (Vec::new(), Vec::new(), Vec::new());
        for game in ranked {
            let list = if is_played(game, now) {
                &mut played
            } else if game.champion.root_for.is_some() || by_rules(guide, game).is_some() {
                &mut picks
            } else {
                &mut quiet
            };
            list.push(game);
        }
        let cards = |list: &[&GameEntry]| {
            list.iter()
                .enumerate()
                .map(|(i, game)| card(guide, game, i + 1, max_swing, now))
                .collect::<String>()
        };
        let (quiet, quiet_cards) = (quiet.len(), cards(&quiet));
        let (played, played_cards) = (played.len(), cards(&played));
        // Once every game has been played, they are the page, so they open.
        let played_open = if picks.is_empty() { " open" } else { "" };
        let picks = cards(&picks);
        if !picks.is_empty() {
            let _ = writeln!(html, "<ol class=\"picks\">\n{picks}</ol>");
        }
        if quiet > 0 {
            let label = match quiet {
                1 => format!("1 game that doesn't matter to the {}", escape(nick)),
                n => format!("{n} games that don't matter to the {}", escape(nick)),
            };
            let _ = writeln!(
                html,
                "<details class=\"fold fold-quiet\"><summary>{label}</summary><ol>\n{quiet_cards}</ol></details>"
            );
        }
        if played > 0 {
            let label = match played {
                1 => "1 game played".to_string(),
                n => format!("{n} games played"),
            };
            let _ = writeln!(
                html,
                "<details class=\"fold fold-played\"{played_open}><summary>{label}</summary><ol>\n{played_cards}</ol></details>"
            );
        }
    }
    html += "</section>\n";
    html
}

/// The games, biggest Super Bowl swing first; ties keep schedule order.
pub fn ranked(games: &[GameEntry]) -> Vec<&GameEntry> {
    let mut ranked: Vec<&GameEntry> = games.iter().collect();
    ranked.sort_by(|a, b| b.champion.swing.abs().total_cmp(&a.champion.swing.abs()));
    ranked
}

/// Whether `game` kicked off long enough before `now` to count as played.
fn is_played(game: &GameEntry, now: f64) -> bool {
    kickoff::status(&game.gameday, game.gametime.as_deref(), now) == kickoff::Status::Played
}

/// The side the rules alone take in `game` (BEAR-024).
pub(crate) fn by_rules<'a>(guide: &'a Guide, game: &GameEntry) -> Option<&'a Help> {
    guide.clinch.as_ref()?.help(&game.id)
}

/// One game's card, as `GameRow` draws it for the Super Bowl goal.
fn card(guide: &Guide, game: &GameEntry, rank: usize, max_swing: f64, now: f64) -> String {
    let s = &game.champion;
    let (away, home) = (nickname(&game.away), nickname(&game.home));
    let when = kickoff::game_label(&game.id, &game.gameday, game.gametime.as_deref());
    let status = kickoff::status(&game.gameday, game.gametime.as_deref(), now);
    let played = status == kickoff::Status::Played;
    let home_p = percent(game.home_win_probability);
    let chance = match game.odds_source.as_str() {
        "line" => format!("{home} {home_p} to win (betting line)"),
        "elo" => format!("{home} {home_p} to win (Elo, no line yet)"),
        _ => format!("{home} {home_p} to win"),
    };
    let pick = s.root_for.as_deref().filter(|_| !played);
    let certain = by_rules(guide, game).filter(|_| !played);
    let class = match (pick.is_some() || certain.is_some(), rank <= 2) {
        _ if played => "game played",
        (false, _) => "game neutral",
        (true, true) => "game top-pick",
        (true, false) => "game",
    };
    let mut html = format!(
        "<li class=\"{class}\" data-game=\"{}\"><div class=\"game-main\"><div class=\"matchup\"><div class=\"teams\"><span class=\"ds-num ds-eyebrow rank-badge\">#{rank}</span><h3 class=\"game-name\">{} at {}</h3>",
        escape(&game.id),
        escape(away),
        escape(home),
    );
    if status == kickoff::Status::InProgress {
        html += "<span class=\"ds-pill live\">In progress</span>";
    }
    let _ = write!(
        html,
        "</div><span class=\"ds-num meta\">{} \u{b7} {}</span>",
        escape(&when),
        escape(&chance)
    );
    if let Some(line) = watch_line(guide, &game.id) {
        let _ = write!(
            html,
            "<span class=\"watch-on\">Watch: {} \u{b7} <a class=\"watch-link\" href=\"{}\">Watch plan</a></span>",
            escape(&line),
            Place::Watch.href(Some(&guide.team))
        );
    }
    html += "</div><div class=\"pick\">";
    // Where the odds are too close to pick a side, the rules still can.
    html += &match certain.filter(|_| pick.is_none()) {
        Some(help) => format!(
            "<span class=\"ds-pill root\" data-tone=\"accent\">Root for the {}</span>",
            escape(name(&help.root_for))
        ),
        None => verdict(game, s, pick, played, max_swing),
    };
    html += "</div></div>";
    if let Some(help) = certain {
        let _ = write!(html, "<p class=\"certain\">{}</p>", escape(&help.line));
    }
    if let Some(line) = trade_off(guide, game, pick) {
        let _ = write!(html, "<p class=\"trade-off\">{}</p>", escape(&line));
    }
    html += &why_and_feedback(guide, game, certain.is_some() && pick.is_none());
    html += "</li>\n";
    html
}

/// Why a `pick` that costs playoff odds stands, as the app's card says it.
fn trade_off(guide: &Guide, game: &GameEntry, pick: Option<&str>) -> Option<String> {
    TradeOff {
        team: &guide.team,
        home: &game.home,
        away: &game.away,
        champion_pick: pick,
        small: game.champion.tier == Tier::Small.name(),
        playoff_pick: game.playoffs.root_for.as_deref(),
        playoffs_if_home_wins: game.playoffs.if_home_wins,
        playoffs_if_away_wins: game.playoffs.if_away_wins,
    }
    .line()
}

/// The card's one row that opens: "Why it matters" and, on this week's
/// guide, its feedback button. Closed, as the app draws it.
fn why_and_feedback(guide: &Guide, game: &GameEntry, by_rules: bool) -> String {
    let s = &game.champion;
    // The first reason of a game with no pick only says there is none, so a
    // game the rules make a pick starts at the second.
    let skip = usize::from(by_rules);
    let why = s.why.get(skip..).unwrap_or_default();
    if why.is_empty() && guide.week.is_none() {
        return String::new();
    }
    let summary = match why.len() {
        0 => "Tell us what you think".to_string(),
        n => format!("Why it matters ({n})"),
    };
    let mut html = format!("<details class=\"why-disclosure\"><summary>{summary}</summary>");
    if !why.is_empty() {
        html += "<ul class=\"why\">";
        for reason in why {
            let _ = write!(html, "<li>{}</li>", escape(reason));
        }
        html += "</ul>";
    }
    if guide.week.is_some() {
        let _ = write!(
            html,
            "<div class=\"disagree\" role=\"group\" aria-label=\"Feedback on {} at {}\"><button type=\"button\" class=\"disagree-button\" aria-expanded=\"false\" disabled>Disagree? Tell us why</button></div>",
            escape(nickname(&game.away)),
            escape(nickname(&game.home))
        );
    }
    html += "</details>";
    html
}

/// The pick, its swing and the meter, or why there is none.
fn verdict(
    game: &GameEntry,
    s: &SwingEntry,
    pick: Option<&str>,
    played: bool,
    max_swing: f64,
) -> String {
    let Some(team) = pick else {
        let label = if played {
            "Played, updating soon"
        } else {
            match s.tier.as_str() {
                "none" => "Can't matter",
                "small" => "Too close to call",
                _ => "Doesn't matter",
            }
        };
        return format!("<span class=\"ds-pill root\">{label}</span>");
    };
    // A pick whose direction didn't hold under every second opinion is a
    // lean, shown as the page shows it (decision 0017).
    let flips: Vec<Setting> = s
        .flips_under
        .iter()
        .filter_map(|n| Setting::from_name(n))
        .collect();
    let (class, label) = if lean_line(&flips).is_some() {
        ("ds-pill root lean", "Probably the")
    } else {
        ("ds-pill root", "Root for the")
    };
    let mut html = format!(
        "<span class=\"{class}\" data-tone=\"accent\">{label} {}</span><span class=\"ds-num impact\">+{} Super Bowl odds</span>",
        escape(name(team)),
        percent(s.swing.abs())
    );
    if game.playoffs.root_for.is_some() {
        let gain = if team == game.home {
            game.playoffs.swing
        } else {
            -game.playoffs.swing
        };
        let sign = if gain < 0.0 { '\u{2212}' } else { '+' };
        let _ = write!(
            html,
            "<span class=\"ds-num impact secondary\">{sign}{} playoff odds</span>",
            percent(gain.abs())
        );
    }
    let _ = write!(
        html,
        "<div class=\"meter\" aria-hidden=\"true\"><span class=\"meter-fill pct-{}\"></span></div>",
        meter_step(s.swing.abs(), max_swing)
    );
    html
}

/// The meter's fill as a `pct-<n>` class in steps of 5 (style.css): the
/// app sets the exact width as a style, which the CSP allows from script
/// but not in the HTML.
fn meter_step(swing: f64, max_swing: f64) -> u32 {
    if max_swing <= 0.0 {
        return 0;
    }
    let pct = (swing / max_swing * 100.0).clamp(4.0, 100.0);
    // 0 to 100 after the clamp, so the cast keeps every value.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let step = ((pct / 5.0).round() as u32 * 5).max(5);
    step
}

/// The channel and service for the team's own game this week, in market.
pub(crate) fn watch_line(guide: &Guide, id: &str) -> Option<String> {
    let watch = guide.watch.as_ref()?;
    let game = watch.in_market.games.iter().find(|g| g.id == id)?;
    let offer = watch
        .offers
        .iter()
        .find(|o| o.id == game.watch)
        .map_or(game.watch.as_str(), |o| o.name.as_str());
    let outlets: Vec<&str> = game
        .outlets
        .iter()
        .map(|code| match code.as_str() {
            "NFLN" => "NFL Network",
            "PRIME" => "Prime Video",
            "NETFLIX" => "Netflix",
            "YOUTUBE" => "YouTube",
            "PEACOCK" => "Peacock",
            "LOCAL" => "local station",
            other => other,
        })
        .collect();
    Some(format!("{} \u{b7} {offer}", outlets.join(", ")))
}

/// The footer's one line: when the guide was built, with what it was
/// computed from behind it, then How it works.
fn footer(guide: &Guide) -> String {
    let mut html = format!(
        "<footer><div class=\"footer-line\"><details class=\"footer-more\"><summary>Updated {}</summary><p>From {} simulated seasons.</p>",
        escape(&kickoff::moment_label(&guide.generated_at)),
        guide.simulations,
    );
    match &guide.latest_game {
        Some(g) => {
            let _ = write!(
                html,
                "<p>Latest game included: {} {} at {} {} ({}).</p>",
                escape(nickname(&g.away)),
                g.away_score,
                escape(nickname(&g.home)),
                g.home_score,
                escape(&g.gameday)
            );
        }
        None => html += "<p>No games of this season are included yet.</p>",
    }
    let _ = writeln!(
        html,
        "</details><a href=\"{}\">How it works</a></div></footer>",
        Place::How.href(Some(&guide.team))
    );
    html
}

/// A probability as a percentage, with more decimals as it gets smaller so
/// tiny NFC North odds still show (decision 0007); shared with the app and
/// the prerendered pages.
pub use bear_down_core::words::percent;

/// Text made safe inside HTML.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Context as _;

    fn sample() -> Guide {
        let json = include_str!("../../web/public/rooting.json");
        match serde_json::from_str(json) {
            Ok(guide) => guide,
            Err(error) => panic!("the sample guide should parse: {error}"),
        }
    }

    #[test]
    fn draws_the_masthead_scoreboard_and_cards_like_the_app() {
        let guide = sample();
        let html = render(&guide);
        assert!(html.starts_with("<div id=\"prerender\""));
        assert!(html.contains("<header class=\"ds-masthead\">"));
        // Tab's first stop, and where it goes (WCAG 2.4.1).
        assert!(html.contains("class=\"prerender\">\n<a class=\"skip-link\" href=\"#prerender-content\">Skip to content</a>\n<header"));
        assert!(html.contains("<div id=\"prerender-content\" tabindex=\"-1\"></div>\n<main>"));
        assert!(
            html.contains("<h2 class=\"sr-only\">The week's games</h2>\n<section class=\"games\">")
        );
        assert!(html.contains("<span class=\"ds-display brand-wordmark\">Bear Down</span>"));
        assert!(html.contains("<option value=\"CHI\" selected>Chicago Bears</option>"));
        assert_eq!(html.matches("<option value=").count(), 32);
        // The site's menu, as on every page (decision 0021).
        assert!(html.contains("<a href=\"/\" aria-current=\"page\">Picks</a>"));
        assert!(html.contains("<a href=\"/stats/CHI\">Stats</a>"));
        assert!(html.contains("<a href=\"/injuries#chi\">Injuries</a>"));
        assert!(html.contains("<a href=\"/how-it-works\">How it works</a>"));
        assert!(html.contains("<p class=\"ds-eyebrow week\">Week 12, 2026 season</p>"));
        assert!(html.contains("<h2>Chicago Bears <span class=\"ds-num record\">9-2</span></h2>"));
        assert!(html.contains("<dt>Make the playoffs</dt><dd class=\"ds-num ds-stat\">97%</dd>"));
        assert!(html.contains("All four NFC North teams in the divisional round"));
        assert_eq!(html.matches("<li class=\"game").count(), guide.games.len());
        // Every control waits for the app.
        assert_eq!(
            html.matches("<button").count(),
            html.matches(" disabled>").count() - html.matches("<select").count()
        );
    }

    #[test]
    fn says_what_the_page_is_for_while_there_are_picks() {
        let line = "</h2><p class=\"purpose\">Who to root for this week to help the Bears.</p>";
        assert!(render(&sample()).contains(line));
        let mut out = sample();
        out.focus.odds.playoffs = 0.0;
        assert!(!render(&out).contains("class=\"purpose\""));
        let mut idle = sample();
        idle.games.clear();
        assert!(!render(&idle).contains("class=\"purpose\""));
    }

    #[test]
    fn ranks_by_the_super_bowl_swing_with_every_card_closed() {
        let guide = sample();
        let html = render(&guide);
        let biggest = ranked(&guide.games)[0];
        let first = html.split("<li class=\"game").nth(1).unwrap_or_default();
        assert!(
            first.contains(&format!("data-game=\"{}\"", biggest.id)),
            "{first}"
        );
        assert!(
            first.contains("#1</span><h3 class=\"game-name\">Seahawks at 49ers</h3>"),
            "{first}"
        );
        assert!(first.contains("Root for the Seattle Seahawks</span><span class=\"ds-num impact\">+1.5% Super Bowl odds</span>"), "{first}");
        assert!(
            first.contains(
                "<span class=\"ds-num impact secondary\">\u{2212}1.4% playoff odds</span>"
            ),
            "{first}"
        );
        assert!(
            first.contains("</div></div><p class=\"trade-off\">A trade-off: a Seahawks win lowers the Bears' playoff odds to "),
            "{first}"
        );
        assert_eq!(html.matches("class=\"trade-off\"").count(), 1);
        assert!(
            first.contains("Sun, Nov 29 \u{b7} 4:25 PM ET \u{b7} 49ers 59% to win (betting line)"),
            "{first}"
        );
        assert_eq!(
            html.matches("<details class=\"why-disclosure\" open")
                .count(),
            0
        );
        assert_eq!(
            html.matches("<details class=\"why-disclosure\">").count(),
            guide.games.len()
        );
    }

    #[test]
    fn folds_the_games_that_dont_matter_and_puts_feedback_behind_why() {
        let guide = sample();
        let html = render(&guide);
        let quiet = guide
            .games
            .iter()
            .filter(|g| g.champion.root_for.is_none())
            .count();
        assert!(
            html.contains(&format!(
                "<details class=\"fold fold-quiet\"><summary>{quiet} games that don't matter to the Bears</summary>"
            )),
            "{html}"
        );
        let picks = html
            .split("<ol class=\"picks\">")
            .nth(1)
            .unwrap_or_default();
        let picks = picks.split("</ol>").next().unwrap_or_default();
        assert_eq!(
            picks.matches("<li class=\"game").count(),
            guide.games.len() - quiet
        );
        // Feedback opens from the same row as why.
        assert!(html.contains("</ul><div class=\"disagree\" role=\"group\""));
        // The footer is one line, what it was computed from behind the time.
        assert!(html.contains(
            "<footer><div class=\"footer-line\"><details class=\"footer-more\"><summary>Updated "
        ));
        assert!(html.contains("<p class=\"ds-eyebrow week\">Week 12, 2026 season</p></div>"));
    }

    #[test]
    fn the_rules_make_the_pick_where_the_odds_make_none() -> anyhow::Result<()> {
        let mut guide = sample();
        let game = guide
            .games
            .iter()
            .find(|game| game.champion.root_for.is_none())
            .context("the sample has a game with no pick")?;
        let (id, away) = (game.id.clone(), game.away.clone());
        guide.clinch = Some(serde_json::from_value(serde_json::json!({
            "goals": [],
            "helps": [{"id": id, "root_for": away, "line": "It counts toward the NFC North."}],
        }))?);
        let html = games(&guide, 0.0);
        let (shown, folded) = html.split_once("fold-quiet").context("a fold")?;
        assert!(shown.contains(&id) && !folded.contains(&id));
        assert!(shown.contains("<p class=\"certain\">It counts toward the NFC North.</p>"));
        assert!(shown.contains(&format!("Root for the {}</span></div>", name(&away))));
        Ok(())
    }

    #[test]
    fn a_pick_that_flips_under_a_second_opinion_is_a_lean() {
        let html = render(&sample());
        let steelers = html
            .split("<li class=\"game")
            .find(|card| card.contains("Broncos at Steelers"))
            .unwrap_or_default();
        assert!(
            steelers.contains(
                "<span class=\"ds-pill root lean\" data-tone=\"accent\">Probably the Pittsburgh Steelers</span>"
            ),
            "{steelers}"
        );
        assert!(html.contains("<span class=\"ds-pill root\" data-tone=\"accent\">Root for the"));
    }

    #[test]
    fn the_header_is_the_one_the_app_shows_when_the_guide_was_built() {
        let mut guide = sample();
        // Built two days after the Thanksgiving win: the win banner.
        let html = render(&guide);
        assert!(
            html.contains("<p class=\"banner-headline\">Bears win! Chicago 39, Lions 35.</p>"),
            "{html}"
        );
        // Built on a game day: hype for the game, with the cry.
        guide.generated_at = "2026-11-30T14:00:00Z".to_string();
        guide.banner = None;
        let game = &mut guide.games[0];
        game.away = "CHI".to_string();
        game.home = "PHI".to_string();
        game.gameday = "2026-11-30".to_string();
        game.gametime = Some("20:15".to_string());
        let html = render(&guide);
        assert!(
            html.contains("<p class=\"banner-headline\">Gameday! Bears at Eagles.</p>"),
            "{html}"
        );
        assert!(html.contains("<p class=\"banner-cry\">Bear Down!</p>"));
    }

    #[test]
    fn the_watch_plan_is_in_the_menu_not_above_the_games() -> anyhow::Result<()> {
        let mut guide = sample();
        assert!(!render(&guide).contains("watch-link"));
        guide.watch = Some(serde_json::from_str(include_str!(
            "../../web/tests/fixtures/watch-chi.json"
        ))?);
        let html = render(&guide);
        assert!(html.contains("<a href=\"/watch\">Watch</a>"), "{html}");
        assert!(!html.contains("streaming guide"), "{html}");
        Ok(())
    }

    #[test]
    fn says_when_there_is_nothing_to_root_for() {
        let mut guide = sample();
        guide.focus.odds.playoffs = 0.0;
        // The Bears' week 12 game is already played, with no watch plan.
        assert!(render(&guide).contains("nothing left to root for"));
        let mut guide = sample();
        guide.games.clear();
        assert!(render(&guide).contains("No games this week."));
    }

    #[test]
    fn a_team_that_is_out_still_sees_its_own_game() -> anyhow::Result<()> {
        let mut guide = sample();
        guide.team = "PHI".to_string();
        guide.banner = None;
        guide.focus.odds.playoffs = 0.0;
        guide.generated_at = "2026-11-25T14:00:00Z".to_string();
        let html = render(&guide);
        assert!(
            html.contains("so no result can change their chances."),
            "{html}"
        );
        assert_eq!(html.matches("<li class=\"game").count(), 1);
        assert!(html.contains("<li class=\"game top-pick\" data-game=\"2026_12_PHI_DAL\">"));
        assert!(html.contains("Eagles at Cowboys</h3></div><span class=\"ds-num meta\">Thu, Nov 26 \u{b7} 4:30 PM ET \u{b7} Cowboys 74% to win (betting line)</span>"), "{html}");
        assert!(html.contains("data-tone=\"accent\">Root for the Philadelphia Eagles</span>"));
        assert!(html.contains("<a href=\"/schedule?team=PHI\">See every game this week</a>"));
        // Nothing to rank, so no goal tabs and no ranking line.
        assert!(!html.contains("games-head"));
        assert!(!html.contains("Ranked by"));

        // Its game played and in the guide: the next one, and how to see it.
        guide.team = "CHI".to_string();
        guide.watch = Some(serde_json::from_str(include_str!(
            "../../web/tests/fixtures/watch-chi.json"
        ))?);
        let html = render(&guide);
        assert_eq!(html.matches("<li class=\"game").count(), 1);
        assert!(html.contains("<span class=\"watch-on\">Watch: "), "{html}");

        // Week 18 before the league sets its time.
        guide.generated_at = "2027-01-04T14:00:00Z".to_string();
        let plan = guide.watch.as_mut().context("a watch plan")?;
        let last = plan.in_market.games.last_mut().context("a game")?;
        last.gametime = None;
        let html = render(&guide);
        assert!(
            html.contains("<span class=\"ds-num meta\">Jan 9 or 10, time not set</span>"),
            "{html}"
        );

        // In the playoffs it has none.
        guide.round = Some("divisional".to_string());
        assert!(!render(&guide).contains("<li class=\"game"));
        Ok(())
    }

    #[test]
    fn formats_like_the_app() {
        assert_eq!(percent(0.97), "97%");
        assert_eq!(percent(0.99631), "99.6%");
        assert_eq!(percent(0.015), "1.5%");
        assert_eq!(percent(0.00044), "0.044%");
        assert_eq!(percent(0.0), "0%");

        assert!(now_ms(&sample()).is_finite());
        assert_eq!(meter_step(1.0, 1.0), 100);
        assert_eq!(meter_step(0.37, 1.0), 35);
        assert_eq!(meter_step(0.001, 1.0), 5);
        assert_eq!(meter_step(0.5, 0.0), 0);
    }
}
