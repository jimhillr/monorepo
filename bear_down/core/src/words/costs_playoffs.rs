//! The line on a Super Bowl pick that costs the team playoff odds, for the
//! game's card in `web/src/main.rs` and `cli/src/prerender.rs`. The card
//! already shows both numbers ("+0.050% Super Bowl odds", "−2.7% playoff
//! odds"); this says why the pick stands anyway.

use crate::names::nickname;

/// A game whose two goals disagree, read from its two swings in
/// `rooting.json`.
#[derive(Debug, Clone, Copy)]
pub struct TradeOff<'a> {
    /// The guide's team.
    pub team: &'a str,
    pub home: &'a str,
    pub away: &'a str,
    /// The pick on the Super Bowl goal.
    pub champion_pick: Option<&'a str>,
    /// Whether the pick's gain is too near the "doesn't matter" line to be
    /// sure it is over it ([`crate::Tier::Small`]).
    pub small: bool,
    /// The pick on the playoff goal.
    pub playoff_pick: Option<&'a str>,
    /// The team's playoff odds after each result.
    pub playoffs_if_home_wins: f64,
    pub playoffs_if_away_wins: f64,
}

impl TradeOff<'_> {
    /// "A trade-off: a Packers win lowers the Lions' playoff odds to 97.3%,
    /// from 100% with a Bears win. But when the Lions do get in, it leaves
    /// them a better shot at the Super Bowl." `None` unless both goals have
    /// a pick and they differ.
    ///
    /// The second sentence always holds: a team wins the Super Bowl only
    /// from the playoffs, so if a result makes the playoffs less likely and
    /// the Super Bowl more likely, its chance once in the playoffs is up.
    pub fn line(&self) -> Option<String> {
        let (pick, other) = (self.champion_pick?, self.playoff_pick?);
        if pick == other {
            return None;
        }
        let (with_pick, with_other) = if pick == self.home {
            (self.playoffs_if_home_wins, self.playoffs_if_away_wins)
        } else {
            (self.playoffs_if_away_wins, self.playoffs_if_home_wins)
        };
        let places = if (with_other - with_pick).abs() < 0.005 {
            2
        } else {
            1
        };
        let team = nickname(self.team);
        let edge = if self.small {
            " The gain is tiny, so this one is close."
        } else {
            ""
        };
        Some(format!(
            "A trade-off: {} win lowers the {team}' playoff odds to {}, from {} with {} win. But when the {team} do get in, it leaves them a better shot at the Super Bowl.{edge}",
            with_article(pick),
            odds(with_pick, places),
            odds(with_other, places),
            with_article(other),
        ))
    }
}

/// "a Packers", "an Eagles".
fn with_article(team: &str) -> String {
    let name = nickname(team);
    let article = if name.starts_with(['A', 'E', 'I', 'O', 'U']) {
        "an"
    } else {
        "a"
    };
    format!("{article} {name}")
}

/// Odds with a fixed number of places, so two that are close still read
/// apart. Only a certain chance says "100%" or "0%", as in
/// [`super::percent`].
fn odds(p: f64, places: usize) -> String {
    if p <= 0.0 {
        return "0%".to_string();
    }
    if p >= 1.0 {
        return "100%".to_string();
    }
    let step = 0.1_f64.powi(i32::try_from(places).unwrap_or(1));
    let shown = (p * 100.0).clamp(step, 100.0 - step);
    format!("{shown:.places$}%")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Friday 2026-12-25's Packers at Bears, for the Lions.
    const LIONS: TradeOff = TradeOff {
        team: "DET",
        home: "CHI",
        away: "GB",
        champion_pick: Some("GB"),
        small: true,
        playoff_pick: Some("CHI"),
        playoffs_if_home_wins: 1.0,
        playoffs_if_away_wins: 0.97257,
    };

    #[test]
    fn a_pick_that_costs_playoff_odds_says_why_it_stands() {
        assert_eq!(
            LIONS.line().as_deref(),
            Some(
                "A trade-off: a Packers win lowers the Lions' playoff odds to 97.3%, from 100% with a Bears win. But when the Lions do get in, it leaves them a better shot at the Super Bowl. The gain is tiny, so this one is close."
            )
        );
        let clear = TradeOff {
            small: false,
            ..LIONS
        };
        let line = clear.line().unwrap_or_default();
        assert!(line.ends_with("a better shot at the Super Bowl."), "{line}");
    }

    /// The same week's Rams at Seahawks, for the Vikings: 0.19 points apart.
    #[test]
    fn a_small_cost_keeps_enough_places_to_show() {
        let vikings = TradeOff {
            team: "MIN",
            home: "SEA",
            away: "LA",
            champion_pick: Some("LA"),
            small: false,
            playoff_pick: Some("SEA"),
            playoffs_if_home_wins: 0.98611,
            playoffs_if_away_wins: 0.9842,
        };
        let line = vikings.line().unwrap_or_default();
        assert!(
            line.contains("to 98.42%, from 98.61% with a Seahawks win"),
            "{line}"
        );
    }

    #[test]
    fn goals_that_agree_or_have_no_pick_say_nothing() {
        for (champion_pick, playoff_pick) in [
            (Some("GB"), Some("GB")),
            (Some("GB"), None),
            (None, Some("CHI")),
            (None, None),
        ] {
            let game = TradeOff {
                champion_pick,
                playoff_pick,
                ..LIONS
            };
            assert_eq!(game.line(), None);
        }
    }

    #[test]
    fn only_a_certain_chance_says_100_percent() {
        assert_eq!(odds(1.0, 1), "100%");
        assert_eq!(odds(0.99999, 1), "99.9%");
        assert_eq!(odds(0.99999, 2), "99.99%");
        assert_eq!(odds(0.00001, 1), "0.1%");
        assert_eq!(odds(0.0, 1), "0%");
        assert_eq!(with_article("PHI"), "an Eagles");
    }
}
