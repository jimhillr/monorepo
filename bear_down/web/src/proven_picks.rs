//! The proven picks as Picks and Schedule show them (decision 0027): what the
//! calculator says of each game, which part of the page it goes in and its
//! words. The app (`main.rs`, `week_ahead.rs`) and the prerendered page
//! (`cli/src/prerender.rs`, `cli/src/places/schedule.rs`) both compile this
//! file, so they can't come to say different things. A game the calculator
//! hasn't settled keeps its estimated pick.

use bear_down_core::names::{name, nickname};
use serde::{Deserialize, Serialize};

use crate::pick_words::{self, a_win, capitalized};

/// This week's games without the team in them, each in one of the four.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Proven {
    /// The version of the picks that gave these answers, like `4.0`.
    #[serde(default)]
    pub version: String,
    /// The proven sides, from the biggest swing to the smallest.
    pub sides: Vec<ProvenSide>,
    /// Ids of the games that leave the team's seed the same whoever wins.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cannot_matter: Vec<String>,
    /// Ids of the games whose side the stated assumptions don't settle.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_proven: Vec<String>,
    /// Ids of the games the search stopped on before it knew.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub out_of_time: Vec<String>,
}

/// One proven side.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvenSide {
    /// The nflverse game id.
    pub id: String,
    /// The team whose win helps.
    pub root_for: String,
    /// `every_finish` when its win never gives the worse seed, whatever else
    /// happens; `curve` when that rests on the yearly win chances.
    pub by: String,
    /// At least how much its win adds to the team's chance of winning the
    /// Super Bowl on the curve, in billionths. For the order.
    pub swing: i64,
}

impl ProvenSide {
    pub fn every_finish(&self) -> bool {
        self.by == "every_finish"
    }
}

/// What the page says of a game without an estimate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// The team's own game, on a page of proven picks.
    Own,
    Side(ProvenSide),
    /// It isn't settled by the stated assumptions, and more time won't help.
    EitherWay,
    CannotMatter,
}

impl Proven {
    /// The answer for game `id`; `None` where the estimates still pick. `own`
    /// is whether it is the team's own game.
    pub fn answer(&self, id: &str, own: bool) -> Option<Answer> {
        let has = |ids: &[String]| ids.iter().any(|game| game == id);
        if own {
            return self.leads().then_some(Answer::Own);
        }
        if let Some(side) = self.sides.iter().find(|side| side.id == id) {
            return Some(Answer::Side(side.clone()));
        }
        if has(&self.not_proven) {
            return Some(Answer::EitherWay);
        }
        has(&self.cannot_matter).then_some(Answer::CannotMatter)
    }

    /// Whether the page is one of proven picks: some game has a proven side,
    /// or no game is left to the estimates.
    fn leads(&self) -> bool {
        let settled = !self.cannot_matter.is_empty() || !self.not_proven.is_empty();
        !self.sides.is_empty() || settled && self.out_of_time.is_empty()
    }
}

/// What a card says of a game with an [`Answer`], in place of the odds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    /// The team to root for.
    pub pick: Option<String>,
    /// The pill: the pick, or why there is none.
    pub pill: String,
    /// The one line of why.
    pub line: String,
    /// What is proven, under "Why it matters", before [`LINK`].
    pub proof: Option<String>,
}

/// The pill on a game whose side isn't settled.
pub const EITHER_WAY: &str = "Could go either way";

/// The link after what is proven, to `/help/how-we-pick`.
pub const LINK: &str = "How we pick a side";
pub const LINK_TO: &str = "/help/how-we-pick";

impl Answer {
    /// The words for the guide of `team`. `rule` is the side the clinching
    /// rules take in the same game, with their line: the reason, when they
    /// agree.
    pub fn card(&self, team: &str, away: &str, home: &str, rule: Option<(&str, &str)>) -> Card {
        let nick = nickname(team);
        let rooted = |pick: &str, line: String, proof: Option<String>| Card {
            pick: Some(pick.to_string()),
            pill: format!("Root for the {}", name(pick)),
            line: rule
                .filter(|(side, _)| *side == pick)
                .map_or(line, |(_, words)| words.to_string()),
            proof,
        };
        match self {
            Answer::Own => rooted(team, format!("The {nick}' own game."), None),
            Answer::Side(side) => {
                let pick = side.root_for.as_str();
                let other = if pick == home { away } else { home };
                let (win, theirs) = (a_win(pick), a_win(other));
                let win = capitalized(&win);
                if side.every_finish() {
                    rooted(
                        pick,
                        format!("{win} can only help the {nick}' seed."),
                        Some(format!(
                            "Proven: however the other games go, {} never gives the {nick} a worse seed than {theirs}.",
                            a_win(pick)
                        )),
                    )
                } else {
                    rooted(
                        pick,
                        format!("{win} gives the {nick} the better chance at the Super Bowl."),
                        Some(format!(
                            "Proven by adding up every way the season can finish, each as likely as past seasons say for teams with these records: the {nick} win the Super Bowl more often after {} than after {theirs}.",
                            a_win(pick)
                        )),
                    )
                }
            }
            Answer::EitherWay => Card {
                pick: None,
                pill: EITHER_WAY.to_string(),
                line: format!("Neither result is proven better for the {nick}."),
                proof: None,
            },
            Answer::CannotMatter => Card {
                pick: None,
                pill: "Doesn't matter".to_string(),
                line: pick_words::cannot_matter(team),
                proof: None,
            },
        }
    }

    /// Where the game goes. `strength` is whether the rules say that it moves
    /// strength of victory only, on the same side.
    pub fn spot(&self, strength: bool) -> Spot {
        match self {
            Answer::Own => Spot::Own,
            Answer::Side(_) if strength => Spot::Tiebreaker,
            Answer::Side(_) => Spot::Side,
            Answer::EitherWay => Spot::EitherWay,
            Answer::CannotMatter => Spot::Quiet,
        }
    }

    /// How far down its part a proven side goes, the biggest swing first.
    pub fn down(&self) -> i64 {
        match self {
            Answer::Side(side) => -side.swing,
            _ => 0,
        }
    }
}

/// Which part of the page a game goes in, from the top.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    Own,
    Side,
    Tiebreaker,
    /// A pick of the estimates.
    Estimate,
    EitherWay,
    /// Folded: it doesn't matter.
    Quiet,
}

pub const TIEBREAKER: &str = "Only for a tiebreaker";
pub const NOT_PROVEN_YET: &str = "Our estimates, not proven yet";

/// The games in the open list in their parts, each under its heading. The
/// first part has none, and neither do the estimates on a page without a
/// proven side.
pub fn parts<T>(games: Vec<(Spot, i64, T)>) -> Vec<(Option<&'static str>, Vec<T>)> {
    let proven = games
        .iter()
        .any(|(spot, ..)| matches!(spot, Spot::Side | Spot::Tiebreaker));
    let part = |spot: Spot| match spot {
        Spot::Own | Spot::Side => 0,
        Spot::Tiebreaker => 1,
        Spot::Estimate if proven => 2,
        Spot::Estimate => 0,
        Spot::EitherWay | Spot::Quiet => 3,
    };
    let mut games = games;
    games.sort_by_key(|(spot, down, _)| {
        let after_own = proven && *spot != Spot::Own;
        (part(*spot), after_own, *down)
    });
    let headings = [
        None,
        Some(TIEBREAKER),
        Some(NOT_PROVEN_YET),
        Some(EITHER_WAY),
    ];
    let mut parts: Vec<_> = headings.map(|heading| (heading, Vec::new())).into();
    for (spot, _, game) in games {
        parts[part(spot)].1.push(game);
    }
    parts.retain(|(_, games)| !games.is_empty());
    parts
}

/// The line over the games on a page with a proven side.
pub fn order(nick: &str) -> String {
    format!(
        "Proven picks come first, starting with the ones that help the {nick}' Super Bowl chances most."
    )
}

/// The closed line over the `n` folded games. `proven` is whether each is
/// proven unable to change the seed.
pub fn quiet(n: usize, nick: &str, proven: bool) -> String {
    match (n, proven) {
        (1, true) => format!("1 game can't change the {nick}' seed"),
        (n, true) => format!("{n} games can't change the {nick}' seed"),
        (1, false) => format!("1 game that doesn't matter to the {nick}"),
        (n, false) => format!("{n} games that don't matter to the {nick}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn side(id: &str, root_for: &str, by: &str, swing: i64) -> ProvenSide {
        ProvenSide {
            id: id.to_string(),
            root_for: root_for.to_string(),
            by: by.to_string(),
            swing,
        }
    }

    fn proven() -> Proven {
        Proven {
            version: "4.0".to_string(),
            sides: vec![
                side("a", "KC", "curve", 9),
                side("b", "PHI", "every_finish", 0),
            ],
            cannot_matter: vec!["c".to_string()],
            not_proven: vec!["d".to_string()],
            out_of_time: vec!["e".to_string()],
        }
    }

    #[test]
    fn a_proven_side_shows_however_small() {
        let card = |id: &str, rule| {
            proven()
                .answer(id, false)
                .map(|answer| answer.card("CHI", "HOU", "PHI", rule))
        };
        let small = card("b", None);
        assert_eq!(
            small.as_ref().map(|card| card.pill.as_str()),
            Some("Root for the Philadelphia Eagles")
        );
        assert_eq!(
            small.map(|card| card.line).as_deref(),
            Some("An Eagles win can only help the Bears' seed.")
        );
        // The rules' own line where they take the same side, never the other.
        let line = |rule| card("b", Some(rule)).map(|card| card.line);
        assert_eq!(line(("PHI", "Theirs.")).as_deref(), Some("Theirs."));
        assert_ne!(line(("HOU", "Theirs.")).as_deref(), Some("Theirs."));
        assert_eq!(card("c", None).and_then(|card| card.pick), None);
        assert_eq!(
            card("d", None).map(|card| card.pill).as_deref(),
            Some(EITHER_WAY)
        );
        // What isn't settled is left to the estimates.
        assert_eq!(card("e", None), None);
    }

    #[test]
    fn the_teams_own_game_is_a_pick_on_a_page_of_proven_picks() {
        assert_eq!(proven().answer("own", true), Some(Answer::Own));
        let early = Proven {
            sides: Vec::new(),
            ..proven()
        };
        assert_eq!(early.answer("own", true), None);
        let settled = Proven {
            out_of_time: Vec::new(),
            ..early
        };
        assert_eq!(settled.answer("own", true), Some(Answer::Own));
        assert_eq!(Proven::default().answer("own", true), None);
    }

    #[test]
    fn the_parts_go_from_proven_to_estimated_to_either_way() {
        let games = vec![
            (Spot::Estimate, 0, "estimate"),
            (Spot::EitherWay, 0, "either"),
            (Spot::Tiebreaker, -5, "tie"),
            (Spot::Side, -1, "small"),
            (Spot::Side, -9, "big"),
            (Spot::Own, 0, "own"),
        ];
        assert_eq!(
            parts(games),
            vec![
                (None, vec!["own", "big", "small"]),
                (Some(TIEBREAKER), vec!["tie"]),
                (Some(NOT_PROVEN_YET), vec!["estimate"]),
                (Some(EITHER_WAY), vec!["either"]),
            ]
        );
    }

    #[test]
    fn without_a_proven_side_the_estimates_stay_as_they_were() {
        let games = vec![
            (Spot::Estimate, 0, "first"),
            (Spot::Own, 0, "own"),
            (Spot::Estimate, 0, "last"),
        ];
        assert_eq!(parts(games), vec![(None, vec!["first", "own", "last"])]);
    }

    #[test]
    fn the_words_have_no_number_and_no_lean() {
        for by in ["every_finish", "curve"] {
            let answer = Answer::Side(side("a", "KC", by, 9));
            let card = answer.card("CHI", "SEA", "KC", None);
            let said = [
                card.pill,
                card.line,
                card.proof.unwrap_or_default(),
                order("Bears"),
            ];
            for line in said {
                assert!(
                    !line.contains(|c: char| c.is_ascii_digit()) && !line.contains("lean"),
                    "{line}"
                );
            }
        }
        assert_eq!(
            quiet(1, "Bears", true),
            "1 game can't change the Bears' seed"
        );
        assert_eq!(
            quiet(4, "Bears", false),
            "4 games that don't matter to the Bears"
        );
    }
}
