//! Watch (BEAR-013, decision 0021): every word of the watch plan, for
//! `WatchView` and `MarketPicker` in `web/src/watch_view.rs` (with the
//! helpers in `web/src/watch.rs`) and for `cli/src/places/watch.rs`, which
//! each draw it from the guide's `watch` (`docs/rooting-json.md`).

use super::schedule::outlet_name;
use crate::kickoff;

/// What the section says before the season's plan exists.
pub const NOT_READY: &str = "The watch plan isn't ready for this season yet.";

/// What the section says once the regular season is over.
pub const NO_GAMES_LEFT: &str = "No regular-season games left.";

/// The game list's heading.
pub const GAMES_HEADING: &str = "Game by game";

/// What the section says while week 18's channels aren't set.
pub const WEEK_18_UNKNOWN: &str = "Week 18 channels come after week 17, so it isn't counted yet.";

/// The plan's steps' heading.
pub const STEPS_HEADING: &str = "Subscribe and cancel";

/// The prices' heading.
pub const PRICES_HEADING: &str = "Prices";

/// The deals' heading.
pub const DEALS_HEADING: &str = "Possible deals";

/// The small print under the prices.
pub const PRICES_NOTE: &str = "Before tax, with ads, no free trials; a monthly plan runs 30 days. Deals aren't in the total: who gets them depends on you. Prices change: check before you buy.";

/// The sponsor note under the prices, before and after its link.
pub const SPONSOR_BEFORE: &str =
    "Bear Down earns nothing from these services. Saved money? You can ";
pub const SPONSOR_LINK: &str = "sponsor Bear Down";
pub const SPONSOR_AFTER: &str = ".";

/// The small print on a game whose channel the league's rule sets.
pub const RULE_SOURCE: &str = "Set by the CBS and FOX rule";

/// The market picker: its label, its two answers and its help.
pub const MARKET_LABEL: &str = "TV ";
pub const IN_MARKET: &str = "In market";
pub const OUT_OF_MARKET: &str = "Out of market";
pub const MARKET_HELP_LABEL: &str = "Am I in market?";
pub const NEVER_ASK: &str =
    "We never ask for your address or location; the answer stays in this browser.";

/// The picker's question, for screen readers.
pub fn market_question(nick: &str) -> String {
    format!("Are you in the {nick}' home TV market?")
}

/// The help's first line.
pub fn market_help(nick: &str) -> String {
    format!(
        "In market: your local CBS and FOX carry the {nick}' Sunday afternoon games. Elsewhere in the US: out."
    )
}

/// The heading: "Watch the Bears".
pub fn heading(nick: &str) -> String {
    format!("Watch the {nick}")
}

/// The sentence under the heading, in market (`Some` market name) or out.
pub fn explain(in_market: Option<&str>) -> String {
    let place = match in_market {
        Some(market) => format!("in the {market} home market"),
        None => "out of market".to_string(),
    };
    format!("The cheapest way to see every regular-season game left, no antenna, {place}.")
}

/// The words after the total: " for 15 of 16 games".
pub fn total_tail(counted: usize, games: usize) -> String {
    format!(" for {counted} of {games} games")
}

/// "$37.97".
pub fn dollars(cents: u64) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}

/// "$8.99 a month" or "$108.00 for the season".
pub fn price(cents: u32, period: &str) -> String {
    let amount = dollars(u64::from(cents));
    if period == "season" {
        format!("{amount} for the season")
    } else {
        format!("{amount} a month")
    }
}

/// One price, before its source link: "Prime Video: $8.99 a month,
/// checked Sat, Dec 5".
pub fn price_line(name: &str, price: &str, checked: &str) -> String {
    format!("{name}: {price}, checked {}", kickoff::label(checked, None))
}

/// One deal, before its source link: "… Checked Sat, Dec 5, ends Thu,
/// Dec 31".
pub fn deal_line(text: &str, checked: &str, ends: Option<&str>) -> String {
    let mut line = format!("{text} Checked {}", kickoff::label(checked, None));
    if let Some(ends) = ends {
        line += &format!(", ends {}", kickoff::label(ends, None));
    }
    line
}

/// A step's date, before the step: "Sat, Dec 5: ".
pub fn step_date(start: &str) -> String {
    format!("{}: ", kickoff::label(start, None))
}

/// One line of the subscribe-and-cancel plan.
pub fn step(name: &str, cents: u32, games: usize, cancel_by: Option<&str>) -> String {
    let price = dollars(u64::from(cents));
    let games = match games {
        1 => "1 game".to_string(),
        n => format!("{n} games"),
    };
    match cancel_by {
        Some(date) => format!(
            "{name}, {price}: cancel by {} ({games})",
            kickoff::label(date, None)
        ),
        None => format!("{name}, {price} for the rest of the season ({games})"),
    }
}

/// The outlets a fan reads for a game: the local simulcast only matters in
/// market, so it is left out of the list otherwise.
pub fn outlets_label(outlets: &[String], in_market: bool) -> String {
    let names: Vec<&str> = outlets
        .iter()
        .filter(|code| in_market || code.as_str() != "LOCAL")
        .map(|code| outlet_name(code))
        .collect();
    if names.is_empty() {
        "Not set yet".to_string()
    } else {
        names.join(", ")
    }
}

/// How a game is watched under the plan, in words, from its `watch`
/// value and, when that is an offer id, the offer's name.
pub fn watched_on<'a>(watch: &str, offer: Option<&'a str>) -> &'a str {
    match watch {
        "free" => "Free",
        "unavailable" => "No plan shows it",
        "unknown" => "Channel not set yet",
        _ => offer.unwrap_or(""),
    }
}

/// The line under a game: its outlets and what the plan watches it on.
pub fn game_line(watch: &str, offer: Option<&str>, outlets: &[String], in_market: bool) -> String {
    let on = watched_on(watch, offer);
    if watch == "unknown" {
        return on.to_string();
    }
    format!("{} \u{b7} {on}", outlets_label(outlets, in_market))
}

/// Where a game's channel comes from (BEAR-013): a dated source for a game
/// the season file lists, or the league's rule for Sunday afternoons.
#[derive(Clone, Debug, PartialEq)]
pub enum ChannelSource {
    /// `text` ("Checked Dec 5" plus any words before the link) and the
    /// link, when the source has one.
    Checked { text: String, url: Option<String> },
    /// Set by the league's CBS and FOX rule ([`RULE_SOURCE`]).
    Rule,
}

/// Where a game's channel comes from (`source` `None`: the league's rule),
/// or `None` when the page has nothing to say because it isn't set yet.
pub fn channel_source(
    watch: &str,
    outlets: &[String],
    source: Option<&str>,
    checked: Option<&str>,
) -> Option<ChannelSource> {
    if watch == "unknown" || outlets.is_empty() {
        return None;
    }
    let Some(source) = source else {
        return Some(ChannelSource::Rule);
    };
    let date = checked
        .map(|day| kickoff::label(day, None))
        .unwrap_or_default();
    let (words, url) = match source.find("https://") {
        Some(at) => (
            source[..at].trim().trim_end_matches(':').trim(),
            Some(source[at..].trim().to_string()),
        ),
        None => (source.trim(), None),
    };
    let mut text = if date.is_empty() {
        "Checked".to_string()
    } else {
        format!("Checked {date}")
    };
    if !words.is_empty() {
        text = format!("{text}: {words}");
    }
    Some(ChannelSource::Checked { text, url })
}

/// Services' names in order, repeats dropped: "FOX One, Peacock and
/// Prime Video".
pub fn services_list(services: &[&str]) -> String {
    let mut names: Vec<&str> = Vec::new();
    for name in services {
        if !names.contains(name) {
            names.push(name);
        }
    }
    match names.as_slice() {
        [] => String::new(),
        [one] => (*one).to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The summary that opens the plans for fewer games (Jim, 2026-12-22:
/// fans buy "the most economical option.. so most games for [minimum]
/// cost"): "Pay less, miss some games: 2 cheaper plans".
pub fn fewer_summary(plans: usize) -> String {
    match plans {
        1 => "Pay less, miss some games: 1 cheaper plan".to_string(),
        n => format!("Pay less, miss some games: {n} cheaper plans"),
    }
}

/// One plan for fewer games: "$8.99 for 1 of 3 games: Prime Video".
pub fn fewer_line(total_cents: u64, shows: usize, games: usize, services: &[&str]) -> String {
    format!(
        "{}{}: {}",
        dollars(total_cents),
        total_tail(shows, games),
        services_list(services)
    )
}

/// One game a plan for fewer games leaves out: "Chiefs at 49ers, Sun,
/// Dec 27, on FOX".
pub fn missed_game(matchup: &str, gameday: &str, outlets: &[String], in_market: bool) -> String {
    format!(
        "{matchup}, {}, on {}",
        kickoff::label(gameday, None),
        outlets_label(outlets, in_market)
    )
}

/// The line that lists what a plan for fewer games leaves out.
pub fn misses(games: &[String]) -> String {
    format!("Misses {}", games.join("; "))
}

/// Under the plans for fewer games.
pub const FEWER_NOTE: &str = "Each is the most games you can see for its price. A flex can still move a game it shows to a service it doesn't buy.";

/// The line that names the runner-up plan: "For $7.04 more: FOX One and
/// YouTube TV, 3 subscriptions instead of 7", from what it costs on top
/// (`extra_cents`), its services' names in order (repeats are dropped),
/// and how many subscriptions each plan takes.
pub fn runner_up_line(extra_cents: u64, services: &[&str], now: usize, then: usize) -> String {
    let services = services_list(services);
    let count = |n: usize| match n {
        1 => "1 subscription".to_string(),
        n => format!("{n} subscriptions"),
    };
    let compare = if now == then {
        format!("{}, the same number", count(then))
    } else {
        format!("{} instead of {now}", count(then))
    };
    let price = if extra_cents == 0 {
        "For the same price".to_string()
    } else {
        format!("For {} more", dollars(extra_cents))
    };
    format!("{price}: {services}, {compare}")
}

/// The line under the total when some of the fan's games could move to a
/// service the plan doesn't cover: how many, and the most it could cost if
/// every one moved (Jim, 2026-12-22: an average hides that one flex can
/// cost a whole month of a service). "2 of your games could move to a
/// service this plan doesn't cover. If both did, up to $27.98 more".
/// `None` when no game could.
pub fn flex_line(games: usize, worst_cents: u64) -> Option<String> {
    let (count, all) = match games {
        0 => return None,
        1 => ("1 of your games could".to_owned(), "it did"),
        2 => ("2 of your games could".to_owned(), "both did"),
        n => (format!("{n} of your games could"), "they all did"),
    };
    let start = format!("{count} move to a service this plan doesn't cover");
    Some(if worst_cents == 0 {
        start
    } else {
        format!("{start}. If {all}, up to {} more", dollars(worst_cents))
    })
}

/// How many games the likely `moves` (each a game's id and what the move
/// adds, in US cents) are of, and what they add if every one happened, for
/// [`flex_line`]: a game that could go two ways counts once, at the dearer.
pub fn flex_worst<'a>(moves: impl IntoIterator<Item = (&'a str, u64)>) -> (usize, u64) {
    let mut worst: Vec<(&str, u64)> = Vec::new();
    for (id, added_cents) in moves {
        match worst.iter_mut().find(|(known, _)| *known == id) {
            Some((_, cents)) => *cents = (*cents).max(added_cents),
            None => worst.push((id, added_cents)),
        }
    }
    (worst.len(), worst.iter().map(|(_, cents)| cents).sum())
}

/// What follows [`flex_line`].
pub const FLEX_TAIL: &str = ". The league can move (\"flex\") a game into or out of a night slot, and so to another service, 6 to 21 days ahead.";

/// A chance as plain odds: "1 in 4", or "3 in 5" from even odds up.
pub fn odds(chance: f64) -> String {
    if chance < 0.5 {
        let one_in = (1.0 / chance.max(0.001)).round();
        format!("1 in {one_in}")
    } else {
        let in_ten = (chance * 10.0).round().min(9.0);
        format!("{in_ten} in 10")
    }
}

/// The night slot a flex moves a game to, in words.
pub fn window_name(code: &str) -> &str {
    match code {
        "SUN" => "Sunday afternoon",
        "SNF" => "Sunday night",
        "MNF" => "Monday night",
        "TNF" => "Thursday night",
        other => other,
    }
}

/// What could happen to one game: "a 1 in 3 chance it moves to Thursday
/// night on Prime Video (+$8.99)". When the plan as bought (`lost`) would
/// no longer show it, says so: "a 1 in 5 chance it moves to Sunday
/// afternoon on FOX, which your plan doesn't show (+$7.00 to keep it)".
pub fn flex_warning(
    chance: f64,
    window: &str,
    outlet: &str,
    added_cents: u64,
    lost: bool,
) -> String {
    let moves = if window == "SWAP" {
        format!(
            "a {} chance it's switched to {}",
            odds(chance),
            outlet_name(outlet)
        )
    } else {
        format!(
            "a {} chance it moves to {} on {}",
            odds(chance),
            window_name(window),
            outlet_name(outlet)
        )
    };
    match (lost, added_cents) {
        (false, _) => format!("{moves} (+{})", dollars(added_cents)),
        (true, 0) => format!("{moves}, which your plan doesn't show"),
        (true, _) => format!(
            "{moves}, which your plan doesn't show (+{} to keep it)",
            dollars(added_cents)
        ),
    }
}

/// The line on Sunday afternoon switches between CBS and FOX
/// (cross-flexes) that would hurt the plan, shown at any odds since one
/// switch can cost a month of a service (Jim, 2026-12-22): "2 of your
/// Sunday afternoon games could be switched between CBS and FOX, about 1
/// in 63 each. If one is, this plan won't show it: up to $19.99 more to
/// keep it."
pub fn cross_line(games: usize, chance: f64, worst_cents: u64, lost: bool) -> String {
    let count = match games {
        1 => "1 of your Sunday afternoon games".to_owned(),
        n => format!("{n} of your Sunday afternoon games"),
    };
    let each = if games == 1 { "" } else { " each" };
    let start = format!(
        "{count} could be switched between CBS and FOX, about {}{each}",
        odds(chance)
    );
    match (lost, worst_cents) {
        (true, 0) => format!(
            "{start}. If one is, this plan won't show it without a change of plan (at no extra cost)."
        ),
        (true, cents) => format!(
            "{start}. If one is, this plan won't show it: up to {} more to keep it.",
            dollars(cents)
        ),
        (false, cents) => format!("{start}. If one is, up to {} more.", dollars(cents)),
    }
}

/// One line of the list of likely moves: "Lions at Bears, Sun, Jan 3: a 1
/// in 20 chance ...", from the game's [`matchup`](super::schedule::matchup),
/// its day and its [`flex_warning`].
pub fn flex_game(matchup: &str, gameday: &str, warning: &str) -> String {
    format!("{matchup}, {}: {warning}", kickoff::label(gameday, None))
}

/// The summary of the plan that covers the likely flexes now: "Or cover
/// them now for $8.99 more ($56.96 in all)".
pub fn robust_line(robust_cents: u64, plan_cents: u64) -> String {
    format!(
        "Or cover them now for {} more ({} in all)",
        dollars(robust_cents.saturating_sub(plan_cents)),
        dollars(robust_cents)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_reads_in_dollars() {
        assert_eq!(dollars(3797), "$37.97");
        assert_eq!(dollars(5), "$0.05");
        assert_eq!(price(899, "month"), "$8.99 a month");
        assert_eq!(price(10800, "season"), "$108.00 for the season");
        assert_eq!(
            price_line("Prime Video", "$8.99 a month", "2026-12-05"),
            "Prime Video: $8.99 a month, checked Sat, Dec 5"
        );
        assert_eq!(
            deal_line("Half off.", "2026-12-05", Some("2026-12-31")),
            "Half off. Checked Sat, Dec 5, ends Thu, Dec 31"
        );
        assert_eq!(total_tail(15, 16), " for 15 of 16 games");
    }

    #[test]
    fn steps_say_when_to_cancel() {
        assert_eq!(
            step("Prime Video", 899, 1, Some("2026-12-20")),
            "Prime Video, $8.99: cancel by Sun, Dec 20 (1 game)"
        );
        assert_eq!(
            step("FOX One", 1999, 3, None),
            "FOX One, $19.99 for the rest of the season (3 games)"
        );
        assert_eq!(step_date("2026-12-05"), "Sat, Dec 5: ");
    }

    #[test]
    fn a_games_line_names_its_outlets_and_service() {
        let outlets = ["FOX".to_string(), "LOCAL".to_string()];
        assert_eq!(
            game_line("free", None, &outlets, true),
            "FOX, local station \u{b7} Free"
        );
        assert_eq!(
            game_line("fox-one", Some("FOX One"), &outlets, false),
            "FOX \u{b7} FOX One"
        );
        assert_eq!(game_line("unknown", None, &[], true), "Channel not set yet");
        assert_eq!(outlets_label(&["LOCAL".to_string()], false), "Not set yet");
        assert_eq!(watched_on("unavailable", None), "No plan shows it");
    }

    #[test]
    fn a_channel_says_where_it_comes_from() {
        let fox = ["FOX".to_string()];
        assert_eq!(channel_source("unknown", &fox, None, None), None);
        assert_eq!(channel_source("free", &[], None, None), None);
        assert_eq!(
            channel_source("free", &fox, None, None),
            Some(ChannelSource::Rule)
        );
        assert_eq!(
            channel_source(
                "free",
                &fox,
                Some("Thanksgiving: https://example.com/x"),
                Some("2026-12-05")
            ),
            Some(ChannelSource::Checked {
                text: "Checked Sat, Dec 5: Thanksgiving".to_string(),
                url: Some("https://example.com/x".to_string()),
            })
        );
        assert_eq!(
            channel_source("free", &fox, Some("league"), None),
            Some(ChannelSource::Checked {
                text: "Checked: league".to_string(),
                url: None,
            })
        );
    }

    #[test]
    fn the_runner_up_and_flexes_read_plainly() {
        assert_eq!(
            runner_up_line(704, &["FOX One", "YouTube TV", "FOX One"], 7, 3),
            "For $7.04 more: FOX One and YouTube TV, 3 subscriptions instead of 7"
        );
        assert_eq!(
            runner_up_line(0, &["Peacock"], 1, 1),
            "For the same price: Peacock, 1 subscription, the same number"
        );
        assert_eq!(flex_line(0, 0), None);
        assert_eq!(
            flex_line(2, 2798).as_deref(),
            Some(
                "2 of your games could move to a service this plan doesn't cover. If both did, up to $27.98 more"
            )
        );
        assert_eq!(
            flex_line(1, 0).as_deref(),
            Some("1 of your games could move to a service this plan doesn't cover")
        );
        assert_eq!(
            flex_worst([("a", 899), ("b", 1999), ("b", 0), ("a", 1299)]),
            (2, 3298)
        );
        assert_eq!(flex_worst([]), (0, 0));
        assert_eq!(
            flex_game("Lions at Bears", "2027-01-03", "a warning"),
            "Lions at Bears, Sun, Jan 3: a warning"
        );
        assert_eq!(odds(0.3), "1 in 3");
        assert_eq!(odds(0.06), "1 in 17");
        assert_eq!(odds(0.6), "6 in 10");
        assert_eq!(odds(0.002), "1 in 500");
        assert_eq!(
            flex_warning(0.06, "SWAP", "FOX", 1999, true),
            "a 1 in 17 chance it's switched to FOX, which your plan doesn't show (+$19.99 to keep it)"
        );
        assert_eq!(
            cross_line(2, 0.016, 1999, true),
            "2 of your Sunday afternoon games could be switched between CBS and FOX, about 1 in 63 each. If one is, this plan won't show it: up to $19.99 more to keep it."
        );
        assert_eq!(
            cross_line(1, 0.016, 899, false),
            "1 of your Sunday afternoon games could be switched between CBS and FOX, about 1 in 63. If one is, up to $8.99 more."
        );
        assert_eq!(
            flex_warning(0.3, "TNF", "PRIME", 899, false),
            "a 1 in 3 chance it moves to Thursday night on Prime Video (+$8.99)"
        );
        assert_eq!(
            flex_warning(0.2, "SUN", "FOX", 700, true),
            "a 1 in 5 chance it moves to Sunday afternoon on FOX, which your plan doesn't show (+$7.00 to keep it)"
        );
        assert_eq!(
            flex_warning(0.2, "SUN", "CBS", 0, true),
            "a 1 in 5 chance it moves to Sunday afternoon on CBS, which your plan doesn't show"
        );
        assert_eq!(
            robust_line(5696, 4797),
            "Or cover them now for $8.99 more ($56.96 in all)"
        );
    }

    #[test]
    fn the_market_picker_asks_plainly() {
        assert_eq!(
            market_question("Bears"),
            "Are you in the Bears' home TV market?"
        );
        assert!(market_help("Bears").starts_with("In market: your local CBS and FOX"));
        assert_eq!(heading("Bears"), "Watch the Bears");
        assert!(explain(Some("Chicago")).ends_with("in the Chicago home market."));
        assert!(explain(None).ends_with("out of market."));
    }

    #[test]
    fn plans_for_fewer_games_read_plainly() {
        assert_eq!(
            fewer_summary(1),
            "Pay less, miss some games: 1 cheaper plan"
        );
        assert_eq!(
            fewer_summary(3),
            "Pay less, miss some games: 3 cheaper plans"
        );
        assert_eq!(
            fewer_line(1798, 2, 3, &["Prime Video", "Netflix", "Prime Video"]),
            "$17.98 for 2 of 3 games: Prime Video and Netflix"
        );
        assert_eq!(
            missed_game("Chiefs at 49ers", "2026-12-27", &["FOX".to_string()], true),
            "Chiefs at 49ers, Sun, Dec 27, on FOX"
        );
        assert_eq!(misses(&["a".to_string(), "b".to_string()]), "Misses a; b");
    }
}
