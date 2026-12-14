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
use bear_down_core::{Setting, cries, kickoff, lean_line};
use design_system_icons::{IconName, svg};

use crate::rooting::{GameEntry, Guide, SwingEntry};

/// The masthead's crest, as the app draws it.
const CREST: &str = r#"<svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M17.5 6.5c2.6 2.6 2.2 7.2-1.1 10.5S8.5 20.7 5.9 18.1 3.7 10.9 7 7.6 14.9 3.9 17.5 6.5Z"></path><path d="M9.5 14.5l5-5M10.2 11.2l2.6 2.6"></path></svg>"#;

/// The guide's page, inside `<div id="prerender">`.
pub fn render(guide: &Guide) -> String {
    let now = now_ms(guide);
    let mut html = String::from("<div id=\"prerender\" class=\"prerender\">\n");
    html += &masthead(guide);
    html += "<main>\n";
    let _ = writeln!(
        html,
        "<p class=\"tagline\">Which NFL games to root for this week, for {} fans.</p>",
        escape(nickname(&guide.team))
    );
    html += "<div class=\"guide\">\n<div class=\"guide-side\">\n";
    html += &scoreboard(guide, now);
    if let Some(watch) = &guide.watch {
        let _ = writeln!(
            html,
            "<a class=\"schedule-link\" href=\"?view=schedule\">Full schedule and streaming guide: {} to watch every remaining game in market</a>",
            dollars(watch.in_market.total_cents)
        );
    }
    // The full standings are their own static page (decision 0018).
    html += "<p class=\"standings-link\"><a href=\"/standings\">Full NFL standings and playoff seeding</a></p>\n";
    let _ = writeln!(
        html,
        "<p class=\"injuries-link\"><a href=\"/injuries#{}\">This week's injury reports</a></p>",
        escape(&guide.team.to_lowercase())
    );
    // So are the team's stats (`bear_down stats`).
    let _ = writeln!(
        html,
        "<p class=\"stats-link\"><a href=\"/stats/{}\">{} team and player stats</a></p>",
        escape(&guide.team),
        escape(nickname(&guide.team))
    );
    html += &goal_toggle(guide);
    let _ = writeln!(
        html,
        "<p class=\"explain\">Games ranked by how much they move the {}' chance of winning the Super Bowl.</p>",
        escape(nickname(&guide.team))
    );
    html += "</div>\n";
    html += &games(guide, now);
    html += &footer(guide);
    html += "</div>\n";
    html += "<noscript><p class=\"status\">Picking a team, the other rankings, the schedule and feedback need JavaScript.</p></noscript>\n";
    html += "</main>\n</div>\n";
    html
}

/// When the guide was built, the page's clock for anything that depends on
/// the time (the header, whether a game has been played).
fn now_ms(guide: &Guide) -> f64 {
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

/// The masthead, its controls disabled until the app runs.
fn masthead(guide: &Guide) -> String {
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
<h1 class=\"brand\"><span class=\"brand-crest\" aria-hidden=\"true\">{CREST}</span><span class=\"{wordmark}\">{cry}</span></h1>\n\
<div class=\"masthead-controls\">\
<label class=\"team-picker\"><span class=\"team-monogram\" aria-hidden=\"true\">{abbr}</span><span class=\"team-picker-label\">Your team </span><select disabled>{options}</select></label>\
<button type=\"button\" class=\"team-star\" aria-pressed=\"false\" aria-label=\"Always open on the {nick}\" disabled>\u{2606}</button>\
<label class=\"market-picker\"><span class=\"market-picker-label\">TV </span><select aria-label=\"Are you in the {nick}' home TV market?\" disabled><option selected>In market</option><option>Out of market</option></select></label>\
<details class=\"market-help\"><summary aria-label=\"Am I in market?\">{help}</summary><div class=\"market-help-body\"><p>You're in market if your local CBS and FOX stations are the {nick}' home stations, so their Sunday afternoon games are on your local channels. Anywhere else in the US, you're out of market.</p></div></details>\
</div><div class=\"masthead-actions\"><button type=\"button\" class=\"ds-scheme-toggle\" disabled>{moon}Dark</button>\
</div>\n</div></header>\n",
        cry = escape(cry),
        abbr = escape(team),
        options = team_options(team),
        help = svg(IconName::Help, None),
        moon = svg(IconName::Moon, None),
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
        "<div class=\"hero-body\"><div class=\"hero-head\"><div><p class=\"ds-eyebrow week\">{}</p><h2>{} <span class=\"ds-num record\">{record}</span></h2></div></div>",
        escape(&when(guide)),
        escape(name(&guide.team)),
    );
    let odds = &guide.focus.odds;
    html += "<dl class=\"odds\">";
    html += &stat("Win the Super Bowl", odds.champion);
    html += &stat("Make the playoffs", odds.playoffs);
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

/// The header the app shows at `now` (`bear_down_core::gameday`).
fn header(guide: &Guide, now: f64) -> Option<Header> {
    let week = guide.games.iter().map(|g| Fixture {
        gameday: &g.gameday,
        gametime: g.gametime.as_deref(),
        home: &g.home,
        away: &g.away,
    });
    let rest = guide.watch.iter().flat_map(|w| {
        w.in_market.games.iter().map(|g| Fixture {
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
fn when(guide: &Guide) -> String {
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
        None => (true, nfc_north),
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
    let eliminated = guide.focus.odds.playoffs <= 0.0
        || (guide.round.is_some() && guide.focus.odds.champion <= 0.0);
    let mut html = String::from("<section class=\"games\">\n");
    if eliminated {
        let _ = writeln!(
            html,
            "<p class=\"status\">The {} have been eliminated from the playoffs, so there is nothing left to root for this season.</p>",
            escape(nick)
        );
    } else if guide.games.is_empty() {
        html += "<p class=\"status\">No games this week.</p>\n";
    } else {
        html += "<ol>\n";
        let ranked = ranked(&guide.games);
        let max_swing = ranked
            .iter()
            .map(|g| g.champion.swing.abs())
            .fold(0.0_f64, f64::max);
        for (i, game) in ranked.into_iter().enumerate() {
            html += &card(guide, game, i + 1, max_swing, now);
        }
        html += "</ol>\n";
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

/// One game's card, as `GameRow` draws it for the Super Bowl goal.
fn card(guide: &Guide, game: &GameEntry, rank: usize, max_swing: f64, now: f64) -> String {
    let s = &game.champion;
    let (away, home) = (nickname(&game.away), nickname(&game.home));
    let when = kickoff::label(&game.gameday, game.gametime.as_deref());
    let status = kickoff::status(&game.gameday, game.gametime.as_deref(), now);
    let played = status == kickoff::Status::Played;
    let home_p = percent(game.home_win_probability);
    let chance = match game.odds_source.as_str() {
        "line" => format!("{home} {home_p} to win, from the betting line"),
        "elo" => format!("{home} {home_p} to win, Elo estimate, no betting line yet"),
        _ => format!("{home} {home_p} to win"),
    };
    let pick = s.root_for.as_deref().filter(|_| !played);
    let class = match (pick.is_some(), rank <= 2) {
        _ if played => "game played",
        (false, _) => "game neutral",
        (true, true) => "game top-pick",
        (true, false) => "game",
    };
    let mut html = format!(
        "<li class=\"{class}\" data-game=\"{}\"><div class=\"game-main\"><div class=\"matchup\"><span class=\"teams\"><span class=\"ds-num ds-eyebrow rank-badge\">#{rank}</span>{} at {}",
        escape(&game.id),
        escape(away),
        escape(home),
    );
    if status == kickoff::Status::InProgress {
        html += "<span class=\"ds-pill live\">In progress</span>";
    }
    let _ = write!(
        html,
        "</span><span class=\"ds-num meta\">{} \u{b7} {}</span>",
        escape(&when),
        escape(&chance)
    );
    if let Some(line) = watch_line(guide, &game.id) {
        let _ = write!(
            html,
            "<span class=\"watch-on\">Watch: {} \u{b7} <a class=\"schedule-link\" href=\"?view=schedule\">Full schedule and streaming guide</a></span>",
            escape(&line)
        );
    }
    html += "</div><div class=\"pick\">";
    html += &verdict(game, s, pick, played, max_swing);
    html += "</div></div>";
    html += &why_and_feedback(guide, game, rank, played);
    html += "</li>\n";
    html
}

/// The card's "Why it matters" (open on the top two) and its feedback
/// button.
fn why_and_feedback(guide: &Guide, game: &GameEntry, rank: usize, played: bool) -> String {
    let s = &game.champion;
    let mut html = String::new();
    if !s.why.is_empty() {
        let summary = match s.why.len() {
            1 => "Why it matters: 1 reason".to_string(),
            n => format!("Why it matters: {n} reasons"),
        };
        let open = if rank <= 2 && !played { " open" } else { "" };
        let _ = write!(
            html,
            "<details class=\"why-disclosure\"{open}><summary>{summary}</summary><ul class=\"why\">"
        );
        for reason in &s.why {
            let _ = write!(html, "<li>{}</li>", escape(reason));
        }
        html += "</ul></details>";
    }
    if guide.week.is_some() {
        let _ = write!(
            html,
            "<div class=\"disagree\" role=\"group\" aria-label=\"Feedback on {} at {}\"><button type=\"button\" class=\"disagree-button\" aria-expanded=\"false\" disabled>Disagree? Tell us why</button></div>",
            escape(nickname(&game.away)),
            escape(nickname(&game.home))
        );
    }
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
            "Played: the guide updates soon"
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
fn watch_line(guide: &Guide, id: &str) -> Option<String> {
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
            "LOCAL" => "local station",
            other => other,
        })
        .collect();
    Some(format!("{} \u{b7} {offer}", outlets.join(", ")))
}

/// When the guide was built and the latest game in it.
fn footer(guide: &Guide) -> String {
    let mut html = format!(
        "<footer><p>Updated {} from {} simulated seasons. <a href=\"#accuracy\">How accurate is this?</a></p>",
        escape(&timestamp(&guide.generated_at)),
        guide.simulations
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
    html += "</footer>\n";
    html
}

/// A probability as the app shows it (`percent` in `web/src/data.rs`):
/// more decimals as it gets smaller.
pub fn percent(p: f64) -> String {
    let pct = p * 100.0;
    let a = pct.abs();
    if a == 0.0 {
        "0%".to_string()
    } else if a >= 10.0 {
        format!("{pct:.0}%")
    } else if a >= 1.0 {
        format!("{pct:.1}%")
    } else if a >= 0.1 {
        format!("{pct:.2}%")
    } else if a >= 0.001 {
        format!("{pct:.3}%")
    } else if pct > 0.0 {
        "<0.001%".to_string()
    } else {
        "-<0.001%".to_string()
    }
}

/// Cents as dollars: "$37.97".
pub fn dollars(cents: u64) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}

/// "2026-11-24T13:05:00Z" as "2026-11-24 13:05 UTC"; anything else as given.
pub fn timestamp(rfc3339: &str) -> String {
    match (rfc3339.get(..10), rfc3339.get(11..16)) {
        (Some(date), Some(time)) if rfc3339.as_bytes().get(10) == Some(&b'T') => {
            format!("{date} {time} UTC")
        }
        _ => rfc3339.to_string(),
    }
}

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
        assert!(html.contains("<span class=\"ds-display brand-wordmark\">Bear Down</span>"));
        assert!(html.contains("<option value=\"CHI\" selected>Chicago Bears</option>"));
        assert_eq!(html.matches("<option value=").count(), 32);
        assert!(html.contains("for Bears fans."));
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
    fn ranks_by_the_super_bowl_swing_and_opens_the_top_two() {
        let guide = sample();
        let html = render(&guide);
        let biggest = ranked(&guide.games)[0];
        let first = html.split("<li class=\"game").nth(1).unwrap_or_default();
        assert!(
            first.contains(&format!("data-game=\"{}\"", biggest.id)),
            "{first}"
        );
        assert!(first.contains("#1</span>Seahawks at 49ers"), "{first}");
        assert!(first.contains("Root for the Seattle Seahawks</span><span class=\"ds-num impact\">+1.5% Super Bowl odds</span>"), "{first}");
        assert!(
            first.contains(
                "<span class=\"ds-num impact secondary\">\u{2212}1.4% playoff odds</span>"
            ),
            "{first}"
        );
        assert!(
            first.contains(
                "Sun, Nov 29 \u{b7} 4:25 PM ET \u{b7} 49ers 59% to win, from the betting line"
            ),
            "{first}"
        );
        assert_eq!(
            html.matches("<details class=\"why-disclosure\" open>")
                .count(),
            2
        );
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
    fn renders_the_cheapest_way_to_watch() -> anyhow::Result<()> {
        let mut guide = sample();
        assert!(!render(&guide).contains("schedule-link"));
        guide.watch = Some(serde_json::from_str(include_str!(
            "../../web/tests/fixtures/watch-chi.json"
        ))?);
        let html = render(&guide);
        assert!(
            html.contains(
                "Full schedule and streaming guide: $37.97 to watch every remaining game in market"
            ),
            "{html}"
        );
        Ok(())
    }

    #[test]
    fn says_when_there_is_nothing_to_root_for() {
        let mut guide = sample();
        guide.focus.odds.playoffs = 0.0;
        assert!(render(&guide).contains("have been eliminated"));
        let mut guide = sample();
        guide.games.clear();
        assert!(render(&guide).contains("No games this week."));
    }

    #[test]
    fn formats_like_the_app() {
        assert_eq!(percent(0.97), "97%");
        assert_eq!(percent(0.015), "1.5%");
        assert_eq!(percent(0.00044), "0.044%");
        assert_eq!(percent(0.0), "0%");
        assert_eq!(dollars(3797), "$37.97");
        assert_eq!(timestamp("2026-11-26T23:32:47Z"), "2026-11-26 23:32 UTC");
        assert_eq!(timestamp("soon"), "soon");
        assert!(now_ms(&sample()).is_finite());
        assert_eq!(meter_step(1.0, 1.0), 100);
        assert_eq!(meter_step(0.37, 1.0), 35);
        assert_eq!(meter_step(0.001, 1.0), 5);
        assert_eq!(meter_step(0.5, 0.0), 0);
    }
}
