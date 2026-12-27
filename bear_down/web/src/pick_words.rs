//! What a card on Picks says in words, before any number (decision 0024,
//! point 5): the favorite, the reason and how the games are ordered. The
//! app (`main.rs`, `settled.rs`) and the prerendered page
//! (`cli/src/prerender.rs`, `cli/src/settled.rs`) both compile this file,
//! so they can't come to say different things.

use bear_down_core::kickoff::Status;
use bear_down_core::names::nickname;

/// The one closed line under what is certain that holds the odds.
pub const ESTIMATES: &str = "Our estimates";

/// What opens the win chance on the card of a team that is out, which has
/// no "Why it matters".
pub const CHANCE: &str = "Win chance";

/// What is proven of a game without a side by the rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoSide {
    /// No result changes the seed the team ends on.
    CannotMatter,
    /// Some result does.
    CanMatter,
}

impl NoSide {
    /// What the guide's two lists say of game `id`.
    pub fn of(id: &str, cannot: &[String], can: &[String]) -> Option<NoSide> {
        let has = |ids: &[String]| ids.iter().any(|game| game == id);
        if has(cannot) {
            Some(NoSide::CannotMatter)
        } else {
            has(can).then_some(NoSide::CanMatter)
        }
    }
}

/// The pill on a game that the rules prove can matter without giving it a
/// side, where the odds make no pick.
pub const CAN_MATTER: &str = "Can matter";

/// How near even a game is before it has no favorite.
const EVEN: f64 = 0.01;

/// Who is expected to win: "49ers favored", in the past tense once the game
/// has kicked off, since the chance was for before it.
pub fn favorite(status: Status, home_win_probability: f64, home: &str, away: &str) -> String {
    let edge = home_win_probability - 0.5;
    if edge.abs() < EVEN {
        return "No favorite".to_string();
    }
    let team = nickname(if edge > 0.0 { home } else { away });
    match status {
        Status::Upcoming => format!("{team} favored"),
        Status::InProgress | Status::Played => format!("{team} were favored"),
    }
}

/// The line over the games: how they are ordered. `goal` is what they are
/// ranked for, as in "the Bears' Super Bowl chances", and `counting` is
/// whether any counts toward a magic number.
pub fn order(goal: &str, counting: bool) -> String {
    if counting {
        format!(
            "Games that count toward a magic number come first, then the ones that matter most to {goal}."
        )
    } else {
        format!("The games that matter most to {goal} come first.")
    }
}

/// "Why it matters (3)": the row that opens a card's numbers and its
/// `reasons`.
pub fn why_summary(reasons: usize) -> String {
    match reasons {
        0 => "Why it matters".to_string(),
        n => format!("Why it matters ({n})"),
    }
}

/// Why `pick` is the pick, without a number, from the reasons the guide
/// gives (`why` in `docs/rooting-json.md`). The second part is the place in
/// `why` of a reason used as it is, so the card doesn't say it twice.
/// `whom` is who the pick helps, as in "the Bears".
pub fn reason(why: &[String], pick: &str, whom: &str) -> (String, Option<usize>) {
    // The guide leads with whom the team rooted against is a rival of,
    // after the line that marks a lean.
    let lead = why.iter().position(|line| !is_lean(line));
    if let Some((at, line)) = lead.and_then(|at| Some((at, why.get(at)?)))
        && !has_odds(line)
        && !line.starts_with("How it could reach")
    {
        return (line.clone(), Some(at));
    }
    let win = a_win(pick);
    let channel = why
        .iter()
        .find_map(|line| without_odds(line, &win))
        .unwrap_or_else(|| format!("{} helps {whom}.", capitalized(&win)));
    (channel, None)
}

/// Whether `line` is the one that marks a pick as a lean.
pub fn is_lean(line: &str) -> bool {
    line.starts_with("A lean, not a firm pick")
}

/// Whether a reason gives odds. A record ("13-1") is not one.
fn has_odds(line: &str) -> bool {
    line.contains('%') || line.contains(" points") || line.contains("-point ")
}

/// "Seeding, decided by strength of victory: a Chiefs win helps the Bears."
/// from the guide's "Seeding, decided by strength of victory in 4.0% of
/// seasons: a Chiefs win helps the Bears by 0.24 Super Bowl points.", when
/// it is about `win`.
fn without_odds(line: &str, win: &str) -> Option<String> {
    let (how, effect) = line.split_once(": ")?;
    let whom = effect.strip_prefix(win)?.strip_prefix(" helps ")?;
    let (whom, _) = whom.split_once(" by ")?;
    let how = match how.strip_suffix(" of seasons") {
        Some(how) => how.rsplit_once(" in ")?.0,
        None => how,
    };
    Some(format!("{how}: {win} helps {whom}."))
}

/// The line on a Super Bowl pick that costs the team playoff odds. The
/// numbers are in `bear_down_core::words::costs_playoffs`, one tap away.
pub fn trade_off(team: &str) -> String {
    let nick = nickname(team);
    format!("A trade-off: it helps the {nick}' Super Bowl chances but hurts their playoff chances.")
}

/// Said over the numbers when they take the other side, `theirs`, of a game
/// that counts toward a magic number.
pub fn rules_first(theirs: &str) -> String {
    format!(
        "Our estimates lean to the {}, but what counts toward clinching comes first.",
        nickname(theirs)
    )
}

/// Said on a game proven unable to change the seed `team` ends on. It can
/// still change whom they meet.
pub fn cannot_matter(team: &str) -> String {
    format!(
        "No result here can change the {}' seed, however the other games go.",
        nickname(team)
    )
}

/// Said under [`CAN_MATTER`].
pub fn can_matter(team: &str) -> String {
    format!(
        "This game can change the {}' seed. Which result helps depends on other games, or isn't proven yet.",
        nickname(team)
    )
}

/// "a Packers win", "an Eagles win".
fn a_win(team: &str) -> String {
    let name = nickname(team);
    let article = if name.starts_with(['A', 'E', 'I', 'O', 'U']) {
        "an"
    } else {
        "a"
    };
    format!("{article} {name} win")
}

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(why: &[&str]) -> Vec<String> {
        why.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn the_favorite_is_named_without_a_number() {
        let say = |status, p| favorite(status, p, "SF", "SEA");
        assert_eq!(say(Status::Upcoming, 0.59), "49ers favored");
        assert_eq!(say(Status::Upcoming, 0.3), "Seahawks favored");
        assert_eq!(say(Status::Upcoming, 0.505), "No favorite");
        assert_eq!(say(Status::InProgress, 0.59), "49ers were favored");
        assert_eq!(say(Status::Played, 0.3), "Seahawks were favored");
    }

    #[test]
    fn a_reason_without_odds_is_used_as_it_is() {
        let rival =
            "The 49ers (13-1) compete with the Bears (12-3) for NFC playoff spots and seeding.";
        let seeding = "Seeding: a Chiefs win helps the Bears by 0.24 Super Bowl points.";
        assert_eq!(
            reason(&lines(&[rival, seeding]), "KC", "the Bears"),
            (rival.to_string(), Some(0))
        );
        let lean = "A lean, not a firm pick: the answer changes if teams are further from their ratings than we assume.";
        assert_eq!(
            reason(&lines(&[lean, rival, seeding]), "KC", "the Bears"),
            (rival.to_string(), Some(1))
        );
    }

    #[test]
    fn a_reason_with_odds_loses_them() {
        let small = "A small edge: a Chiefs win is better by 0.054 give or take 0.020 Super Bowl points, close to the 0.05-point line.";
        let other = "Wild card: a 49ers win helps the Bears by 0.053 Super Bowl points.";
        let tied = "Seeding, decided by strength of victory in 4.0% of seasons: a Chiefs win helps the Bears by 0.24 Super Bowl points.";
        let field = "NFC playoff field (who else gets in, and where): a Chiefs win helps the Bears by 0.096 Super Bowl points.";
        let say = |why: &[&str]| reason(&lines(why), "KC", "the Bears");
        assert_eq!(
            say(&[small, other, tied]),
            (
                "Seeding, decided by strength of victory: a Chiefs win helps the Bears."
                    .to_string(),
                None
            )
        );
        assert_eq!(
            say(&[field]).0,
            "NFC playoff field (who else gets in, and where): a Chiefs win helps the Bears."
        );
        // Nothing about this pick: only what it means.
        assert_eq!(say(&[small, other]).0, "A Chiefs win helps the Bears.");
        assert_eq!(say(&[]).0, "A Chiefs win helps the Bears.");
        let reach = "How it could reach the Bears, though too slightly to show up in the simulation: they play.";
        assert_eq!(say(&[reach]).0, "A Chiefs win helps the Bears.");
        assert_eq!(
            reason(&[], "PHI", "the Bears").0,
            "An Eagles win helps the Bears."
        );
    }

    #[test]
    fn nothing_here_gives_a_number() {
        let said = [
            order("the Bears' Super Bowl chances", true),
            order("the Bears' Super Bowl chances", false),
            trade_off("CHI"),
            rules_first("CLE"),
            why_summary(0),
        ];
        for line in said {
            assert!(!line.contains(|c: char| c.is_ascii_digit()), "{line}");
        }
        assert_eq!(why_summary(3), "Why it matters (3)");
    }
}
