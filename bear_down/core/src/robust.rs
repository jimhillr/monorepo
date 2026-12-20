//! Second opinions on each pick: whether its direction holds when the
//! simulator's assumptions change (step 5 of
//! `docs/plans/2026-12-prediction-model.md`, finding 4).
//!
//! A pick is clear when its swing is over two standard errors of the
//! simulation, which measures noise, not whether the model is right. So the
//! week is simulated again, with fewer seasons, under each [`Setting`]: the
//! betting lines set aside for Elo alone, and teams' true strength drawn
//! narrower and wider around their ratings than decision 0013's 90 points,
//! and the hot simulator, where each simulated result also moves the two
//! teams' strengths.
//! A pick whose swing points the other way under any of them is a lean, not a firm pick ([`flips_under`]).
//! A second opinion only turns a pick around with evidence: pointing the
//! other way by more than its own standard error ([`turns_around`]).

use crate::sim::{SimConfig, Simulation, Swing, simulate_each};
use crate::{Error, Ratings, Schedule, Season, Team};

/// How many times fewer seasons a second opinion simulates than the guide.
pub const SECOND_OPINION_DIVISOR: u32 = 5;

/// One alternative way to set up the simulator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Setting {
    /// Every game played with Elo win chances, no betting lines and no
    /// market shift in the ratings (decision 0020): what the pick looks
    /// like if the market is wrong about the week.
    EloOnly,
    /// Teams' true strength drawn 50 Elo points around their ratings, well
    /// under decision 0013's 90: the ratings are closer to right than assumed.
    SteadierTeams,
    /// Drawn 150 points around them: the ratings are further off than
    /// assumed.
    ShakierTeams,
    /// The hot simulator (decision 0013): each simulated regular-season
    /// result moves the two teams' drawn strengths by [`HOT_K`] times its
    /// surprise. A swing here mixes what the game changes in the standings
    /// with what its result says about the teams, so it asks whether a pick
    /// holds if this result also says how good the teams really are.
    Hot,
}

/// Elo points times the surprise that one simulated result moves the two
/// teams' strengths in the [`Setting::Hot`] second opinion: the K the
/// ratings themselves are updated with (`EloParams::k`).
pub const HOT_K: f64 = 20.0;

impl Setting {
    /// Every setting, in the order the guide lists them.
    pub const ALL: [Setting; 4] = [
        Setting::EloOnly,
        Setting::SteadierTeams,
        Setting::ShakierTeams,
        Setting::Hot,
    ];

    /// The setting's name in `rooting.json`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Setting::EloOnly => "elo_only",
            Setting::SteadierTeams => "steadier_teams",
            Setting::ShakierTeams => "shakier_teams",
            Setting::Hot => "hot",
        }
    }

    /// The setting with this `rooting.json` name, if any.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Setting> {
        Setting::ALL
            .into_iter()
            .find(|setting| setting.name() == name)
    }

    /// The condition under which the setting's answer holds, in plain
    /// words, to finish "it flips ...".
    #[must_use]
    pub fn condition(self) -> &'static str {
        match self {
            Setting::EloOnly => "if the betting lines are off and team ratings alone are right",
            Setting::SteadierTeams => "if teams are about as good as their ratings say",
            Setting::ShakierTeams => "if teams are further from their ratings than we assume",
            Setting::Hot => "if this result also says how good the teams really are",
        }
    }

    /// The ratings the setting simulates with, or `None` for
    /// [`Setting::EloOnly`], which also sets the betting lines aside.
    fn ratings(self, ratings: &Ratings) -> Option<Ratings> {
        match self {
            Setting::EloOnly => None,
            Setting::SteadierTeams => Some(ratings.with_rating_sd(50.0)),
            Setting::ShakierTeams => Some(ratings.with_rating_sd(150.0)),
            Setting::Hot => Some(ratings.with_hot_k(HOT_K)),
        }
    }
}

/// The week simulated again under one setting.
#[derive(Debug, Clone)]
pub struct SecondOpinion {
    /// The setting it was simulated with.
    pub setting: Setting,
    /// One simulation per team, in the order asked for.
    pub simulations: Vec<Simulation>,
}

/// Simulates the rest of `season` under every [`Setting`], in
/// [`Setting::ALL`]'s order, measuring this week's games on each of
/// `teams`, with `config`'s seed and [`SECOND_OPINION_DIVISOR`] times fewer
/// seasons (at least one).
///
/// # Errors
///
/// Fails as [`simulate_each`] does: for seasons before today's divisions,
/// unknown teams and an empty `teams`.
pub fn second_opinions(
    season: &Season<'_>,
    ratings: &Ratings,
    config: &SimConfig,
    teams: &[Team],
) -> Result<Vec<SecondOpinion>, Error> {
    let config = SimConfig {
        simulations: (config.simulations / SECOND_OPINION_DIVISOR).max(1),
        ..*config
    };
    // The ratings already carry the earlier seasons, so a schedule of this
    // season alone, without its lines, is enough.
    let without_lines = Schedule::from_games(
        season
            .games()
            .iter()
            .cloned()
            .map(|mut game| {
                game.spread_line = None;
                game
            })
            .collect(),
    );
    Setting::ALL
        .into_iter()
        .map(|setting| {
            let simulations = match setting.ratings(ratings) {
                Some(ratings) => simulate_each(season, &ratings, &config, teams)?,
                None => {
                    let elo = ratings.without_market();
                    match without_lines.latest_season() {
                        Some(season) => simulate_each(&season, &elo, &config, teams)?,
                        None => simulate_each(season, &elo, &config, teams)?,
                    }
                }
            };
            Ok(SecondOpinion {
                setting,
                simulations,
            })
        })
        .collect()
}

/// Whether `other`, a second opinion's swing, turns `main` around: it
/// points the other way by more than one of its own standard errors. A
/// second opinion runs a fifth of the seasons, so on a small swing its sign
/// alone is often noise; this asks for evidence before a pick is called a
/// lean.
#[must_use]
pub fn turns_around(main: &Swing, other: &Swing) -> bool {
    let toward = main.swing().signum() * other.swing();
    toward < 0.0 && -toward > other.std_error
}

/// The settings under which `main`'s direction doesn't hold
/// ([`turns_around`]), in the order given. Empty when every second opinion
/// agrees: only then is a pick firm.
#[must_use]
pub fn flips_under(main: &Swing, others: &[(Setting, Swing)]) -> Vec<Setting> {
    others
        .iter()
        .filter(|(_, other)| turns_around(main, other))
        .map(|&(setting, _)| setting)
        .collect()
}

/// The line that marks a pick as a lean, naming the second opinions it
/// doesn't survive (`flips`), as in "A lean, not a firm pick: the answer
/// changes if teams are further from their ratings than we assume." `None`
/// when it survives them all. The CLI puts it first in a lean's `why`, and
/// the page uses it for a pick only its A/B arm makes.
#[must_use]
pub fn lean_line(flips: &[Setting]) -> Option<String> {
    let conditions: Vec<&str> = flips.iter().map(|setting| setting.condition()).collect();
    let (last, rest) = conditions.split_last()?;
    let conditions = if rest.is_empty() {
        (*last).to_string()
    } else {
        format!("{}, or {last}", rest.join(", "))
    };
    Some(format!(
        "A lean, not a firm pick: the answer changes {conditions}."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn swing(home: f64, away: f64) -> Swing {
        Swing {
            if_home_wins: home,
            if_away_wins: away,
            std_error: 0.001,
        }
    }

    #[test]
    fn names_round_trip() {
        for setting in Setting::ALL {
            assert_eq!(Setting::from_name(setting.name()), Some(setting));
            assert_ne!(setting.condition(), "");
        }
        assert_eq!(Setting::from_name("hot"), Some(Setting::Hot));
        assert_eq!(Setting::from_name("warm"), None);
    }

    #[test]
    fn a_pick_turns_around_only_with_evidence() {
        let main = swing(0.10, 0.08);
        // The same way, or the other way by less than its noise: holds.
        assert!(!turns_around(&main, &swing(0.30, 0.01)));
        assert!(!turns_around(&main, &swing(0.0995, 0.1)));
        assert!(!turns_around(&main, &swing(0.09, 0.09)));
        // The other way by more than its noise: turned around.
        assert!(turns_around(&main, &swing(0.08, 0.10)));
        let away = swing(0.08, 0.10);
        assert!(!turns_around(&away, &swing(0.01, 0.02)));
        assert!(turns_around(&away, &swing(0.02, 0.01)));
    }

    #[test]
    fn a_direction_that_differs_between_settings_is_never_firm() {
        let main = swing(0.10, 0.08);
        let others = [
            (Setting::EloOnly, swing(0.11, 0.08)),
            (Setting::SteadierTeams, swing(0.07, 0.08)),
            (Setting::ShakierTeams, swing(0.12, 0.15)),
        ];
        assert_eq!(
            flips_under(&main, &others),
            [Setting::SteadierTeams, Setting::ShakierTeams]
        );
        let agree = [
            (Setting::EloOnly, swing(0.11, 0.08)),
            (Setting::SteadierTeams, swing(0.09, 0.08)),
        ];
        assert_eq!(flips_under(&main, &agree), []);
    }

    #[test]
    fn a_lean_names_what_it_depends_on() {
        assert_eq!(lean_line(&[]), None);
        assert_eq!(
            lean_line(&[Setting::ShakierTeams]).as_deref(),
            Some(
                "A lean, not a firm pick: the answer changes if teams are further from their ratings than we assume."
            )
        );
        assert_eq!(
            lean_line(&[Setting::Hot]).as_deref(),
            Some(
                "A lean, not a firm pick: the answer changes if this result also says how good the teams really are."
            )
        );
        let both = lean_line(&[Setting::EloOnly, Setting::SteadierTeams]).unwrap_or_default();
        assert!(
            both.contains("ratings alone are right, or if teams are about"),
            "{both}"
        );
    }
}
