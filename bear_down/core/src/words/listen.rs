//! The words on listening instead of watching (BEAR-029): the block under
//! the watch plan's total and the line under each of its games.

use super::watch::{dollars, total_tail};
use crate::kickoff;
use crate::listen::{NFL_PLUS, NFL_PLUS_CENTS, Way};
use crate::names::{name, nickname};

/// Some words with one link in them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Linked {
    pub before: &'static str,
    pub link: &'static str,
    pub url: &'static str,
    pub after: &'static str,
}

/// The heading of the block that sets listening beside watching.
pub const HEADING: &str = "Or just listen";

/// What listening costs and how much of the season it covers, beside the
/// plan's total: "$0.00" and " for 5 of 6 games". `None` when no game left
/// is free to hear, and the block says [`NONE_FREE`] instead.
pub fn total(ways: &[Way], games: usize) -> Option<(String, String)> {
    let heard = ways.iter().filter(|way| way.is_free()).count();
    (heard > 0).then(|| (dollars(0), total_tail(heard, games)))
}

/// What the block says when no game left is free to hear.
pub const NONE_FREE: &str = "No game left is free to hear out of market yet.";

/// The paid way to hear the games that have no free stream, before its
/// source link. `None` when every game left with a time is free.
pub fn paid(ways: &[Way]) -> Option<String> {
    ways.iter()
        .any(|way| matches!(way, Way::HomeArea(_)))
        .then(|| {
            format!(
                "NFL+ has the radio call of every game: {} a month, checked {}",
                dollars(u64::from(NFL_PLUS_CENTS)),
                kickoff::label(crate::listen::CHECKED, None)
            )
        })
}

/// How a fan hears one of their team's games, under it in the plan.
pub fn game_line(way: Way) -> Option<Linked> {
    Some(match way {
        Way::Radio(station) => Linked {
            before: "Listen free: ",
            link: station.name,
            url: station.url,
            after: ", on any radio",
        },
        Way::National => Linked {
            before: "Listen free: ",
            link: "Westwood One",
            url: crate::listen::WESTWOOD_ONE,
            after: ", on a phone or computer",
        },
        Way::Computer(station) => Linked {
            before: "Listen free: ",
            link: station.name,
            url: station.url,
            after: ", on a computer (not a phone)",
        },
        Way::HomeArea(_) => Linked {
            before: "Listen: no free stream out of market. ",
            link: "NFL+",
            url: NFL_PLUS,
            after: " has it, paid",
        },
        Way::NotSet => return None,
    })
}

/// What the block says under its price, from the way to hear each game
/// left.
pub fn how(ways: &[Way], in_market: bool, team: &str) -> String {
    let nick = nickname(team);
    if in_market {
        return format!(
            "No subscription: your local station carries every {nick} game, free on any radio."
        );
    }
    let count = |test: fn(&Way) -> bool| ways.iter().filter(|way| test(way)).count();
    let mut parts = Vec::new();
    if count(|way| *way == Way::National) > 0 {
        parts.push("Westwood One has the national games, on a phone or computer.".to_string());
    }
    if count(|way| matches!(way, Way::Computer(_))) > 0 {
        parts.push(
            "On Sunday afternoons a team's own stream works on a computer, not a phone."
                .to_string(),
        );
    }
    match count(|way| matches!(way, Way::HomeArea(_))) {
        0 => {}
        1 => parts.push("1 game has no free stream out of market.".to_string()),
        n => parts.push(format!("{n} games have no free stream out of market.")),
    }
    match count(|way| *way == Way::NotSet) {
        0 => {}
        1 => parts.push("1 game counts once its time is set.".to_string()),
        n => parts.push(format!("{n} games count once their times are set.")),
    }
    parts.join(" ")
}

/// The small print under the block.
pub fn checked_line() -> String {
    format!(
        "Stations and streams checked {}. Each link goes to the station's or team's own page.",
        kickoff::label(crate::listen::CHECKED, None)
    )
}

/// Where a team is from: "Kansas City".
fn home_area(team: &str) -> &str {
    name(team)
        .strip_suffix(nickname(team))
        .map_or(team, str::trim_end)
}

/// The link beside a game anywhere else in the app: its words, short, with
/// their limit, and its page. `None` before the league sets a time.
pub fn link(way: Way) -> Option<(String, &'static str)> {
    let label = match way {
        Way::Radio(_) | Way::National => "Listen free".to_string(),
        Way::Computer(_) => "Listen free on a computer".to_string(),
        Way::HomeArea(station) => {
            format!("Listen free near {}", home_area(station.team))
        }
        Way::NotSet => return None,
    };
    Some((label, way.url()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::listen::{Station, station};

    fn team(abbr: &str) -> &'static Station {
        station(abbr).unwrap_or_else(|| panic!("no station for {abbr}"))
    }

    fn line(way: Way) -> String {
        game_line(way).map_or_else(String::new, |line| {
            format!("{}{}{}", line.before, line.link, line.after)
        })
    }

    #[test]
    fn listening_says_what_it_works_on() {
        assert_eq!(
            line(Way::Radio(team("CHI"))),
            "Listen free: ESPN Chicago 1000 AM, on any radio"
        );
        assert_eq!(
            line(Way::National),
            "Listen free: Westwood One, on a phone or computer"
        );
        assert_eq!(
            line(Way::Computer(team("GB"))),
            "Listen free: 95.7 BIG FM, on a computer (not a phone)"
        );
        assert_eq!(
            line(Way::HomeArea(team("CHI"))),
            "Listen: no free stream out of market. NFL+ has it, paid"
        );
        assert_eq!(game_line(Way::NotSet), None);
        assert_eq!(
            link(Way::HomeArea(team("KC"))),
            Some((
                "Listen free near Kansas City".to_string(),
                "https://www.chiefs.com/listen/"
            ))
        );
        assert_eq!(link(Way::NotSet), None);
    }

    #[test]
    fn listening_counts_what_is_not_free_out_of_market() {
        let ways = [
            Way::National,
            Way::Computer(team("GB")),
            Way::HomeArea(team("CHI")),
            Way::NotSet,
        ];
        assert_eq!(
            how(&ways, false, "CHI"),
            "Westwood One has the national games, on a phone or computer. On Sunday afternoons a team's own stream works on a computer, not a phone. 1 game has no free stream out of market. 1 game counts once its time is set."
        );
        assert_eq!(
            how(&ways[..1], false, "CHI"),
            "Westwood One has the national games, on a phone or computer."
        );
        assert_eq!(
            how(&[Way::Radio(team("CHI"))], true, "CHI"),
            "No subscription: your local station carries every Bears game, free on any radio."
        );
        assert_eq!(
            total(&ways, 4),
            Some(("$0.00".to_string(), " for 2 of 4 games".to_string()))
        );
        assert_eq!(total(&ways[2..], 2), None);
        assert_eq!(
            paid(&ways).as_deref(),
            Some("NFL+ has the radio call of every game: $6.99 a month, checked Tue, Dec 29")
        );
        assert_eq!(paid(&ways[..2]), None);
    }
}
