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
use bear_down_core::words::week;
use bear_down_core::{Setting, Tier, cries, kickoff, lean_line};
use design_system_icons::{IconName, svg};

use crate::clinch::{Goal, Move};
use crate::game_links;
use crate::pick_words::{self, NoSide};
use crate::proven_picks::{self, Answer, Spot};
use crate::rooting::{GameEntry, Guide, SwingEntry};
use crate::settled;

/// The guide's page, inside `<div id="prerender">`.
pub fn render(guide: &Guide) -> String {
    let now = now_ms(guide);
    let mut body = String::from("<div class=\"guide\">\n<div class=\"guide-side\">\n");
    body += &scoreboard(guide, now);
    // Nothing to rank for a team that is out (settled.rs).
    if !settled::is_out(guide) {
        let nick = nickname(&guide.team);
        let sides = |g: &GameEntry| matches!(answer(guide, g), Some(Answer::Side(_)));
        let line = if guide.games.iter().any(|g| !is_played(g, now) && sides(g)) {
            proven_picks::order(nick)
        } else {
            let counts = |g: &GameEntry| by_rules(guide, g).is_some_and(Move::counts);
            pick_words::order(nick, guide.games.iter().any(counts))
        };
        let _ = writeln!(body, "<p class=\"explain\">{}</p>", escape(&line));
    }
    body += "</div>\n";
    body += "<h2 class=\"sr-only\">The week's games</h2>\n";
    body += &games(guide, now);
    body += &footer(guide);
    body += "</div>\n";
    body += "<noscript><p class=\"status\">Picking a team, the schedule and feedback need JavaScript.</p></noscript>\n";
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
    if place != Place::How {
        html += &week_bar(guide);
    }
    html += body;
    // Whose it is, where the app's own footer (`SiteFooter`) says it.
    let _ = writeln!(
        html,
        "<footer class=\"ds-site-footer\"><p class=\"ds-site-footer-by\">{}</p></footer>",
        design_system_copyright::html(design_system_copyright::this_year())
    );
    html += "</main>\n</div>\n";
    html
}

/// The week bar (`WeekBar` in `web/src/week_bar.rs`) for the week being
/// played, disabled until the app runs, which knows the other weeks.
fn week_bar(guide: &Guide) -> String {
    let first = guide
        .played
        .iter()
        .map(|game| (&game.id, &game.gameday, &game.gametime))
        .chain(
            guide
                .games
                .iter()
                .map(|game| (&game.id, &game.gameday, &game.gametime)),
        )
        .min_by_key(|(_, day, time)| (*day, time.is_none(), *time))
        .map_or_else(String::new, |(id, day, time)| {
            kickoff::day_label(id, day, time.as_deref())
        });
    let total = guide.played.len() + guide.games.len();
    let arrow = |label, icon| {
        format!(
            "<button type=\"button\" class=\"week-step\" aria-label=\"{label}\" disabled>{}</button>",
            svg(icon, None)
        )
    };
    format!(
        "<div class=\"week-bar\">{}<select class=\"week-picker\" aria-label=\"{}\" disabled><option>{}</option></select>{}<span class=\"ds-num week-status\">{}</span></div>\n",
        arrow(week::NO_EARLIER, IconName::ChevronLeft),
        week::PICKER,
        escape(&week::now_option(&when(guide))),
        arrow(week::NO_LATER, IconName::ChevronRight),
        escape(&week::status(guide.played.len(), total, &first)),
    )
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
        menu = nav::html(Some(place), Some(team), None),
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
        "<div class=\"hero-body\"><div class=\"hero-head\"><div><h2>{} <span class=\"ds-num record\">{record}</span></h2>{purpose}</div></div>",
        escape(name(&guide.team)),
        purpose = purpose(guide),
    );
    // What is certain first; the odds are estimates, so they wait behind one
    // closed line (decision 0024).
    if let Some(clinch) = &guide.clinch {
        html += &crate::clinch::html::section(clinch);
    }
    let odds = &guide.focus.odds;
    let _ = write!(
        html,
        "<details class=\"estimates\"><summary>{}</summary><dl class=\"odds\">",
        pick_words::ESTIMATES
    );
    html += &stat("Win the Super Bowl", odds.champion);
    if !playoffs_clinched(guide) {
        html += &stat("Make the playoffs", odds.playoffs);
    }
    html += &stat("Reach the divisional round", odds.divisional_round);
    html += "</dl></details></div>\n</section>\n";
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
        // The team's own win, as `web/src/gameday.rs` has it.
        latest_gameday: guide
            .banner
            .as_ref()
            .and_then(|b| b.gameday.as_deref())
            .or(guide.latest_game.as_ref().map(|g| g.gameday.as_str())),
        nickname,
    };
    gameday::header(&schedule, now)
}

/// "Week 13, 2026 season", or the playoff round.
pub(crate) fn when(guide: &Guide) -> String {
    week_words(guide.round.as_deref(), guide.week, guide.season)
}

/// [`when`] for a `round` as `rooting.json` names it, or else a week.
pub(crate) fn week_words(round: Option<&str>, week: Option<u8>, season: u16) -> String {
    let round = match round {
        Some("wild_card") => Some("Wild card round"),
        Some("divisional") => Some("Divisional round"),
        Some("conference") => Some("Conference championships"),
        Some("super_bowl") => Some("Super Bowl"),
        _ => None,
    };
    match (round, week) {
        (Some(round), _) => format!("{round}, {season} season"),
        (None, Some(week)) => format!("Week {week}, {season} season"),
        (None, None) => format!("{season} season"),
    }
}

fn stat(label: &str, value: f64) -> String {
    format!(
        "<div class=\"stat\"><dt>{label}</dt><dd class=\"ds-num ds-stat\">{}</dd></div>",
        percent(value)
    )
}

/// The week's games, in the order [`ranked`] gives them.
fn games(guide: &Guide, now: f64) -> String {
    let nick = nickname(&guide.team);
    let mut html = String::from("<section class=\"games\">\n");
    if settled::is_out(guide) {
        html += &settled::body(guide, now);
    } else if guide.games.is_empty() {
        html += "<p class=\"status\">No games this week.</p>\n";
    } else {
        let ranked = ranked(guide);
        // The picks in their parts (`proven_picks.rs`), then the rest folded
        // into one closed line each, as the app's `Guide` does (decision
        // 0021, part 3). Each list ranks its own games.
        let (mut picks, mut quiet, mut played) = (Vec::new(), Vec::new(), Vec::new());
        for game in ranked {
            if is_played(game, now) {
                played.push(game);
                continue;
            }
            let (spot, down) = match answer(guide, game) {
                Some(answer) => (answer.spot(tiebreaker_only(guide, game)), answer.down()),
                None if by_odds(guide, game).is_some()
                    || by_rules(guide, game).is_some()
                    || no_side(guide, game) == Some(NoSide::CanMatter) =>
                {
                    (Spot::Estimate, 0)
                }
                None => (Spot::Quiet, 0),
            };
            if spot == Spot::Quiet {
                quiet.push(game);
            } else {
                picks.push((spot, down, game));
            }
        }
        let cards = |first: usize, list: &[&GameEntry]| {
            list.iter()
                .enumerate()
                .map(|(i, game)| card(guide, game, first + i, now))
                .collect::<String>()
        };
        // Once every game has been played, they are the page, so they open.
        let played_open = if picks.is_empty() { " open" } else { "" };
        let mut rank = 1;
        for (heading, list) in proven_picks::parts(picks) {
            if let Some(heading) = heading {
                let _ = writeln!(html, "<h2 class=\"part\">{heading}</h2>");
            }
            let part = cards(rank, &list);
            let _ = writeln!(html, "<ol class=\"picks\">\n{part}</ol>");
            rank += list.len();
        }
        if !quiet.is_empty() {
            let proven = quiet.iter().all(|game| cannot_matter(guide, game));
            let label = escape(&proven_picks::quiet(quiet.len(), nick, proven));
            let cards = cards(1, &quiet);
            let _ = writeln!(
                html,
                "<details class=\"fold fold-quiet\"><summary>{label}</summary><ol>\n{cards}</ol></details>"
            );
        }
        if !played.is_empty() {
            let label = match played.len() {
                1 => "1 game played".to_string(),
                n => format!("{n} games played"),
            };
            let cards = cards(1, &played);
            let _ = writeln!(
                html,
                "<details class=\"fold fold-played\"{played_open}><summary>{label}</summary><ol>\n{cards}</ol></details>"
            );
        }
    }
    html += "</section>\n";
    html
}

/// The games that count toward a magic number, those that move strength of
/// victory only, then the rest, each part biggest Super Bowl swing first; ties keep schedule order.
pub fn ranked(guide: &Guide) -> Vec<&GameEntry> {
    let mut ranked: Vec<&GameEntry> = guide.games.iter().collect();
    ranked.sort_by(|a, b| b.champion.swing.abs().total_cmp(&a.champion.swing.abs()));
    ranked.sort_by_key(|game| match by_rules(guide, game) {
        Some(side) if side.counts() => 0,
        Some(_) => 1,
        None => 2,
    });
    ranked
}

/// Whether `game` kicked off long enough before `now` to count as played.
fn is_played(game: &GameEntry, now: f64) -> bool {
    kickoff::status(&game.gameday, game.gametime.as_deref(), now) == kickoff::Status::Played
}

/// The side the rules alone take in `game` (BEAR-024).
pub(crate) fn by_rules<'a>(guide: &'a Guide, game: &GameEntry) -> Option<&'a Move> {
    guide.clinch.as_ref()?.side(&game.id)
}

/// What the rules prove of `game` when they take no side in it.
pub(crate) fn no_side(guide: &Guide, game: &GameEntry) -> Option<NoSide> {
    guide.clinch.as_ref()?.no_side(&game.id)
}

/// Whether `game` is the guide's team's own.
pub(crate) fn own(guide: &Guide, game: &GameEntry) -> bool {
    game.home == guide.team || game.away == guide.team
}

/// What the calculator says of `game`; `None` where the estimates pick.
pub(crate) fn answer(guide: &Guide, game: &GameEntry) -> Option<Answer> {
    guide.proven.as_ref()?.answer(&game.id, own(guide, game))
}

/// Whether the rules take the calculator's side in `game`, but only for
/// strength of victory.
fn tiebreaker_only(guide: &Guide, game: &GameEntry) -> bool {
    match (answer(guide, game), by_rules(guide, game)) {
        (Some(Answer::Side(side)), Some(rule)) => {
            side.root_for == rule.root_for && rule.decided_by == "strength"
        }
        _ => false,
    }
}

/// Whether `game` is proven unable to change the seed.
fn cannot_matter(guide: &Guide, game: &GameEntry) -> bool {
    match answer(guide, game) {
        Some(answer) => answer == Answer::CannotMatter,
        None => no_side(guide, game) == Some(NoSide::CannotMatter) && !own(guide, game),
    }
}

/// The side the odds take in `game`, unless it is proven unable to change
/// the seed. The team's own game keeps it: the page is about it.
fn by_odds<'a>(guide: &Guide, game: &'a GameEntry) -> Option<&'a str> {
    let settled = no_side(guide, game) == Some(NoSide::CannotMatter) && !own(guide, game);
    let root = game.champion.root_for.as_deref();
    root.filter(|_| !settled)
}

/// When the game kicks off, in milliseconds since 1970, for
/// `web/public/first-score.js`: it runs the visitor check before the app has
/// started only while a game is on.
pub(crate) fn kickoff_attr(gameday: &str, gametime: Option<&str>) -> String {
    kickoff::kickoff_ms(gameday, gametime)
        .map_or_else(String::new, |at| format!(" data-kickoff=\"{at:.0}\""))
}

/// One game's card, as `GameRow` draws it for the Super Bowl goal.
fn card(guide: &Guide, game: &GameEntry, rank: usize, now: f64) -> String {
    let s = &game.champion;
    let (away, home) = (nickname(&game.away), nickname(&game.home));
    let when = kickoff::game_label(&game.id, &game.gameday, game.gametime.as_deref());
    let status = kickoff::status(&game.gameday, game.gametime.as_deref(), now);
    let played = status == kickoff::Status::Played;
    // What the calculator settled stands in place of the odds and the rules
    // (`proven_picks.rs`).
    let proven = answer(guide, game).filter(|_| !played).map(|answer| {
        let rule = by_rules(guide, game).map(|rule| (rule.root_for.as_str(), rule.line.as_str()));
        answer.card(&guide.team, &game.away, &game.home, rule)
    });
    let open = proven.is_none();
    // What the rules say about a game makes the pick, and a firm one,
    // whatever the odds say (decision 0024). Only "clinches" and "out of
    // reach" are proven; the line's words keep the two apart.
    let certain = by_rules(guide, game).filter(|_| !played && open);
    let pick = match (&proven, certain) {
        (Some(card), _) => card.pick.as_deref(),
        (None, Some(help)) => Some(help.root_for.as_str()),
        (None, None) => by_odds(guide, game).filter(|_| !played),
    };
    let no_side = no_side(guide, game).filter(|_| !played && open);
    // The team's own game keeps the odds' words.
    let ruled = no_side.filter(|&said| said == NoSide::CanMatter || !own(guide, game));
    let class = match (pick.is_some(), rank <= 2) {
        _ if played => "game played",
        (false, _) => "game neutral",
        (true, true) => "game top-pick",
        (true, false) => "game",
    };
    let mut html = format!(
        "<li class=\"{class}\" data-game=\"{}\"{}><div class=\"game-main\"><div class=\"matchup\"><div class=\"teams\"><span class=\"ds-num ds-eyebrow rank-badge\">#{rank}</span><h3 class=\"game-name\">{} at {}</h3>",
        escape(&game.id),
        kickoff_attr(&game.gameday, game.gametime.as_deref()),
        escape(away),
        escape(home),
    );
    if status == kickoff::Status::InProgress {
        html += "<span class=\"ds-pill live\">In progress</span>";
    }
    let _ = write!(
        html,
        "</div><span class=\"ds-num meta\">{}</span>",
        escape(&when)
    );
    if let Some(line) = watch_line(guide, &game.id) {
        let _ = write!(
            html,
            "<span class=\"watch-on\">Watch: {} \u{b7} <a class=\"watch-link\" href=\"{}\">Watch plan</a></span>",
            escape(&line),
            Place::Watch.href(Some(&guide.team))
        );
    }
    html += &game_links::row(
        &game.id,
        &guide.team,
        &game_links::listen(
            &game.gameday,
            game.gametime.as_deref(),
            (&game.away, &game.home),
            &guide.team,
            now,
        ),
    );
    html += "</div><div class=\"pick\">";
    html += &match &proven {
        Some(card) => pill(false, card.pick.is_some(), &card.pill),
        None => verdict(s, pick, played, certain.is_some(), ruled),
    };
    html += "</div></div>";
    // Why, in words: what the rules say, or the guide's first reason without
    // its numbers.
    let mut why = match &proven {
        Some(_) => Vec::new(),
        None => reasons(s, certain.is_some()),
    };
    if ruled == Some(NoSide::CannotMatter) {
        why.retain(|line| !pick_words::is_lean(line));
    }
    if let Some(card) = &proven {
        let _ = write!(html, "<p class=\"reason\">{}</p>", escape(&card.line));
    } else if let Some(help) = certain {
        let _ = write!(html, "<p class=\"certain\">{}</p>", escape(&help.line));
        for note in help.depends.iter().chain(&help.note) {
            let _ = write!(html, "<p class=\"certain-note\">{}</p>", escape(note));
        }
    } else if let Some(team) = pick {
        let whom = format!("the {}", nickname(&guide.team));
        let (reason, used) = pick_words::reason(&why, team, &whom);
        if let Some(at) = used {
            why.remove(at);
        }
        let _ = write!(html, "<p class=\"reason\">{}</p>", escape(&reason));
    }
    let line = match no_side {
        Some(NoSide::CannotMatter) => Some(pick_words::cannot_matter(&guide.team)),
        Some(NoSide::CanMatter) if pick.is_none() => Some(pick_words::can_matter(&guide.team)),
        _ => None,
    };
    if let Some(line) = line {
        let _ = write!(html, "<p class=\"certain-note\">{}</p>", escape(&line));
    }
    let numbers = match proven {
        Some(card) => Numbers {
            proven_side: card.proof,
            ..Numbers::default()
        },
        None => numbers(guide, game, pick),
    };
    if numbers.trade_off.is_some() {
        let _ = write!(
            html,
            "<p class=\"trade-off\">{}</p>",
            escape(&pick_words::trade_off(&guide.team))
        );
    }
    html += &why_and_feedback(guide, game, &numbers, &why);
    html += "</li>\n";
    html
}

/// The reasons "Why it matters" lists. On a game the rules make a pick, not
/// that the odds make none or that they only lean.
fn reasons(s: &SwingEntry, certain: bool) -> Vec<String> {
    let mut why = s.why.clone();
    if certain {
        why.retain(|line| !pick_words::is_lean(line));
        if s.root_for.is_none() && !why.is_empty() {
            why.remove(0);
        }
    }
    why
}

/// A card's numbers, which "Why it matters" opens.
#[derive(Default)]
struct Numbers {
    /// What the calculator proved, in place of every number.
    proven_side: Option<String>,
    /// What is proven of the side the rules take.
    proven: Option<String>,
    /// The side the odds take when the rules take the other one.
    overruled: Option<String>,
    /// The Super Bowl swing, signed for the team picked.
    impact: Option<String>,
    /// The playoff swing, signed for the same team.
    playoffs: Option<String>,
    trade_off: Option<String>,
}

fn numbers(guide: &Guide, game: &GameEntry, pick: Option<&str>) -> Numbers {
    let s = &game.champion;
    let root = by_odds(guide, game);
    let swung = pick.filter(|_| root.is_some());
    let signed = |team: &str, swing: f64| {
        let gain = if team == game.home { swing } else { -swing };
        let sign = if gain < 0.0 { '\u{2212}' } else { '+' };
        format!("{sign}{}", percent(gain.abs()))
    };
    Numbers {
        proven_side: None,
        proven: pick
            .and(by_rules(guide, game))
            .and_then(|side| side.proven.clone()),
        overruled: root
            .filter(|_| swung.is_some() && pick != root)
            .map(ToString::to_string),
        impact: swung.map(|team| format!("{} Super Bowl odds", signed(team, s.swing))),
        playoffs: swung
            .filter(|_| game.playoffs.root_for.is_some())
            .map(|team| format!("{} playoff odds", signed(team, game.playoffs.swing))),
        trade_off: trade_off(guide, game, pick.filter(|_| pick == root)),
    }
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

/// The card's one row that opens: its numbers, "Why it matters" and, on
/// this week's guide, its feedback button. Closed, as the app draws it.
fn why_and_feedback(guide: &Guide, game: &GameEntry, numbers: &Numbers, why: &[String]) -> String {
    let mut html = format!(
        "<details class=\"why-disclosure\"><summary>{}</summary>",
        pick_words::why_summary(why.len())
    );
    if let Some(theirs) = &numbers.overruled {
        let _ = write!(
            html,
            "<p class=\"overruled\">{}</p>",
            escape(&pick_words::rules_first(theirs))
        );
    }
    if let Some(line) = &numbers.proven_side {
        let _ = write!(
            html,
            "<p class=\"proven\">{} <a href=\"{}\">{}</a></p>",
            escape(line),
            proven_picks::LINK_TO,
            proven_picks::LINK
        );
    }
    if let Some(line) = &numbers.proven {
        let _ = write!(html, "<p class=\"proven\">{}</p>", escape(line));
    }
    if let Some(impact) = &numbers.impact {
        let _ = write!(
            html,
            "<p class=\"ds-num numbers\"><span class=\"impact\">{impact}</span>"
        );
        if let Some(playoffs) = &numbers.playoffs {
            let _ = write!(
                html,
                " \u{b7} <span class=\"impact secondary\">{playoffs}</span>"
            );
        }
        html += "</p>";
    }
    if let Some(line) = &numbers.trade_off {
        let _ = write!(html, "<p class=\"trade-off-odds\">{}</p>", escape(line));
    }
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

/// The pick, or why there is none.
fn verdict(
    s: &SwingEntry,
    pick: Option<&str>,
    played: bool,
    certain: bool,
    no_side: Option<NoSide>,
) -> String {
    let Some(team) = pick else {
        let label = if played {
            "Played, updating soon"
        } else if no_side == Some(NoSide::CanMatter) {
            pick_words::CAN_MATTER
        } else if no_side.is_some() {
            "Doesn't matter"
        } else {
            match s.tier.as_str() {
                "none" => "Can't matter",
                "small" => "Too close to call",
                _ => "Doesn't matter",
            }
        };
        return pill(false, false, label);
    };
    // A pick whose direction didn't hold under every second opinion is a
    // lean, shown as the page shows it (decision 0017).
    let flips: Vec<Setting> = s
        .flips_under
        .iter()
        .filter_map(|n| Setting::from_name(n))
        .collect();
    let lean = !certain && lean_line(&flips).is_some();
    let label = if lean { "Probably the" } else { "Root for the" };
    pill(lean, true, &format!("{label} {}", name(team)))
}

/// A card's pill: a pick or why there is none.
fn pill(lean: bool, pick: bool, label: &str) -> String {
    let class = if lean {
        "ds-pill root lean"
    } else {
        "ds-pill root"
    };
    let tone = if pick { " data-tone=\"accent\"" } else { "" };
    format!("<span class=\"{class}\"{tone}>{}</span>", escape(label))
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

/// A probability as a percentage, with more decimals as it gets smaller, so
/// a long shot's odds still show; shared with the app and the prerendered
/// pages.
pub use bear_down_core::words::percent;

/// Text made safe inside HTML.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Whether two pages are the same but for the copyright year, so a committed
/// page doesn't go out of step each January.
#[cfg(test)]
pub(crate) fn same_page(a: &str, b: &str) -> bool {
    let in_one_year = |page| design_system_copyright::with_year(page, 2026);
    in_one_year(a) == in_one_year(b)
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
        assert!(html.contains("<option>Week 12 (now)</option>"));
        assert!(html.contains("<h2>Chicago Bears <span class=\"ds-num record\">9-2</span></h2>"));
        assert!(html.contains("<dt>Make the playoffs</dt><dd class=\"ds-num ds-stat\">97%</dd>"));
        // One list: no other goal to rank it by (decision 0025).
        assert!(!html.contains("NFC North teams"));
        assert!(!html.contains("Rank games by"));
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
        let biggest = ranked(&guide)[0];
        let first = html.split("<li class=\"game").nth(1).unwrap_or_default();
        assert!(
            first.contains(&format!("data-game=\"{}\"", biggest.id)),
            "{first}"
        );
        assert!(
            first.contains("#1</span><h3 class=\"game-name\">Seahawks at 49ers</h3>"),
            "{first}"
        );
        // Words first: the numbers wait behind the row that opens.
        let (face, opened) = first
            .split_once("<details class=\"why-disclosure\">")
            .unwrap_or_default();
        assert!(!face.contains('%'), "{face}");
        for words in [
            "Sun, Nov 29 \u{b7} 4:25 PM ET</span>",
            "Root for the Seattle Seahawks</span></div></div><p class=\"reason\">The 49ers (9-1) compete",
            "<p class=\"trade-off\">A trade-off: it helps the Bears' Super Bowl chances but hurts",
        ] {
            assert!(face.contains(words), "{face}");
        }
        for number in [
            "<span class=\"impact\">+1.5% Super Bowl odds</span>",
            "<span class=\"impact secondary\">\u{2212}1.4% playoff odds</span>",
            "A trade-off: a Seahawks win lowers the Bears' playoff odds to ",
        ] {
            assert!(opened.contains(number), "{opened}");
        }
        assert_eq!(html.matches("class=\"trade-off\"").count(), 1);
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
        // Whose it is, at the end, with this year (COPY-101).
        let copyright = design_system_copyright::html(design_system_copyright::this_year());
        assert!(html.ends_with(&format!("{copyright}</p></footer>\n</main>\n</div>\n")));
        assert!(html.contains("<option>Week 12 (now)</option>"));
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
            "helps": [],
            "moves": [{"id": id, "root_for": away, "decided_by": "rules", "scenarios": [], "line": "It counts toward the NFC North."}],
        }))?);
        let html = games(&guide, 0.0);
        let (shown, folded) = html.split_once("fold-quiet").context("a fold")?;
        assert!(shown.contains(&id) && !folded.contains(&id));
        assert!(shown.contains("<p class=\"certain\">It counts toward the NFC North.</p>"));
        assert!(shown.contains(&format!("Root for the {}</span></div>", name(&away))));
        Ok(())
    }

    #[test]
    fn a_proven_game_is_folded_away_or_kept_whatever_the_odds_say() -> anyhow::Result<()> {
        let mut guide = sample();
        let find = |picked: bool| {
            guide
                .games
                .iter()
                .find(|game| game.champion.root_for.is_some() == picked && !own(&guide, game))
                .map(|game| game.id.clone())
                .context("a game of each kind")
        };
        let (picked, quiet) = (find(true)?, find(false)?);
        guide.clinch = Some(serde_json::from_value(serde_json::json!({
            "goals": [], "helps": [], "moves": [],
            "cannot_matter": [picked], "can_matter": [quiet],
        }))?);
        let html = games(&guide, 0.0);
        let (shown, folded) = html.split_once("fold-quiet").context("a fold")?;
        assert!(folded.contains(&picked) && !shown.contains(&picked));
        assert!(folded.contains("No result here can change the Bears' seed"));
        assert!(shown.contains(&quiet) && !folded.contains(&quiet));
        assert!(shown.contains("<span class=\"ds-pill root\">Can matter</span>"));
        Ok(())
    }

    #[test]
    fn a_proven_side_shows_whatever_the_odds_say() -> anyhow::Result<()> {
        let mut guide = sample();
        let others = |picked: bool| {
            let games = guide.games.iter().filter(|game| !own(&guide, game));
            games
                .filter(|game| game.champion.root_for.is_some() == picked)
                .map(|game| (game.id.clone(), game.home.clone()))
                .collect::<Vec<_>>()
        };
        let ((quiet, home), estimates) = (others(false)[0].clone(), others(true));
        let [(either, _), (never, _), (open, _), ..] = &estimates[..] else {
            anyhow::bail!("the sample has three picks of the odds");
        };
        guide.proven = Some(serde_json::from_value(serde_json::json!({
            "sides": [{"id": quiet, "root_for": home, "by": "curve", "swing": 0}],
            "not_proven": [either], "cannot_matter": [never], "out_of_time": [open],
        }))?);
        let html = games(&guide, 0.0);
        let at = |what: &str| html.find(what).with_context(|| format!("no {what}"));
        let (estimate, neither) = (
            at("<h2 class=\"part\">Our estimates, not proven yet</h2>")?,
            at("<h2 class=\"part\">Could go either way</h2>")?,
        );
        let fold = at("fold-quiet")?;
        assert!(at(&quiet)? < estimate && at(open)? > estimate);
        assert!(neither < at(either)? && at(either)? < fold && fold < at(never)?);
        let card = html.split("<li ").find(|card| card.contains(&quiet));
        let card = card.context("a card")?;
        assert!(card.contains(&format!("Root for the {}</span>", name(&home))));
        assert!(card.contains("href=\"/help/how-we-pick\"") && !card.contains('%'));
        Ok(())
    }

    #[test]
    fn the_rules_win_where_the_odds_take_the_other_side() -> anyhow::Result<()> {
        let mut guide = sample();
        guide.clinch = Some(serde_json::from_value(serde_json::json!({
            "goals": [],
            "helps": [],
            "moves": [{"id": "2026_12_WAS_ARI", "root_for": "ARI", "decided_by": "rules", "scenarios": [], "line": "It counts toward the NFC North."}],
        }))?);
        let html = render(&guide);
        let first = html.split("<li class=\"game").nth(1).context("a card")?;
        assert!(first.contains("2026_12_WAS_ARI"), "it comes first: {first}");
        assert!(first.contains("Root for the Arizona Cardinals"), "{first}");
        assert!(first.contains("Our estimates lean to the Commanders, but"));
        assert!(first.contains("<span class=\"impact\">\u{2212}"), "{first}");
        assert!(!first.contains("trade-off"), "{first}");
        assert!(html.contains("<p class=\"explain\">Games that count toward a magic number"));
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
        assert!(
            html.contains(
                "<li class=\"game top-pick\" data-game=\"2026_12_PHI_DAL\" data-kickoff=\""
            )
        );
        assert!(html.contains("Eagles at Cowboys</h3></div><span class=\"ds-num meta\">Thu, Nov 26 \u{b7} 4:30 PM ET</span>"), "{html}");
        assert!(!html.contains("why-disclosure"), "{html}");
        assert!(html.contains("data-tone=\"accent\">Root for the Philadelphia Eagles</span>"));
        assert!(html.contains("<a href=\"/schedule?team=PHI\">See every game this week</a>"));
        // Nothing to rank, so no ranking line.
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
    }
}
