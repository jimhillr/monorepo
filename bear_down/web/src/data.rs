//! The `rooting.json` model the `cli` writes, and the pure logic the page
//! uses to rank and describe games. Probabilities are 0..1 floats and teams
//! are nflverse abbreviations.

use bear_down_core::{Setting, Tier, lean_line, tier_against};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Rooting {
    pub generated_at: String,
    /// The inputs key (decision 0019 point 1): two guides with the same key
    /// have the same odds. Missing in older files.
    #[serde(default)]
    pub inputs: Option<String>,
    /// The games whose finals came from our live feed, both live sources
    /// agreeing, before nflverse had them: a provisional guide, which the
    /// page says (fast-guide-refresh step 4). Empty in an ordinary guide
    /// and in older files.
    #[serde(default)]
    pub provisional: Vec<String>,
    pub season: u16,
    pub week: Option<u8>,
    /// The playoff round this week is (`wild_card`, `divisional`,
    /// `conference` or `super_bowl`); missing in the regular season and in
    /// older files.
    #[serde(default)]
    pub round: Option<String>,
    pub simulations: u32,
    pub latest_game: Option<LatestGame>,
    /// The team the guide is for (decision 0011). Missing in older files,
    /// which are all the Bears'.
    #[serde(default = "bears")]
    pub team: String,
    /// That team's record and odds; `bears` in older files.
    #[serde(alias = "bears")]
    pub focus: Focus,
    /// The celebration banner the nightly build worked out: only after a
    /// win by the guide's team. Missing in older files.
    #[serde(default)]
    pub banner: Option<Banner>,
    pub nfc_north_divisional: f64,
    pub games: Vec<Game>,
    /// This week's finished games with the verdicts from before the week
    /// began (the week ahead). Missing when none has finished, and in older
    /// files.
    #[serde(default)]
    pub played: Vec<crate::week_final::Played>,
    /// The cheapest way to watch the team's remaining games (BEAR-013).
    /// Missing in older files and archived weeks.
    #[serde(default)]
    pub watch: Option<crate::watch::Watch>,
    /// What the team has clinched and what it still needs, from results and
    /// tiebreakers alone (BEAR-024). Missing in older files, in the
    /// playoffs and early in a season.
    #[serde(default)]
    pub clinch: Option<crate::clinch::Clinch>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct LatestGame {
    pub id: String,
    pub gameday: String,
    pub away: String,
    pub home: String,
    pub away_score: u16,
    pub home_score: u16,
}

/// The Bears' abbreviation, the team of files without a `team`.
fn bears() -> String {
    bear_down_core::BEARS.to_string()
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Focus {
    pub record: Record,
    pub odds: Odds,
    /// Games ahead of the best division rival; missing in older files.
    #[serde(default)]
    pub division_lead: Option<f64>,
    /// That rival.
    #[serde(default)]
    pub division_rival: Option<String>,
}

/// The celebration banner: a headline and the lines under it, picked by the
/// CLI from the current results (`cli/src/banner.rs`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Banner {
    pub headline: String,
    #[serde(default)]
    pub lines: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Record {
    pub wins: u8,
    pub losses: u8,
    pub ties: u8,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Odds {
    pub playoffs: f64,
    pub divisional_round: f64,
    pub conference_game: f64,
    pub super_bowl: f64,
    pub champion: f64,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Game {
    pub id: String,
    pub gameday: String,
    /// Kickoff, `HH:MM` US Eastern; absent in older guides.
    #[serde(default)]
    pub gametime: Option<String>,
    pub away: String,
    pub home: String,
    pub home_win_probability: f64,
    /// `line` (the betting line) or `elo` (Elo ratings); absent in guides
    /// written before BEAR-007 showed it.
    #[serde(default)]
    pub odds_source: Option<String>,
    pub champion: Swing,
    pub playoffs: Swing,
    pub nfc_north: Swing,
    /// The betting line as the home team's expected margin, for the week
    /// ahead (decision 0018). Missing when there is none, and in older files.
    #[serde(default)]
    pub spread_line: Option<f64>,
    /// Who shows the game. Missing when no broadcast file covers the season,
    /// and in older files and archived weeks.
    #[serde(default)]
    pub tv: Option<crate::week_ahead::Tv>,
}

/// One goal's odds conditioned on a game's result.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Swing {
    pub if_home_wins: f64,
    pub if_away_wins: f64,
    /// `if_home_wins - if_away_wins`.
    pub swing: f64,
    /// The standard error of `swing`. Missing in older files, and null when
    /// nothing was simulated.
    #[serde(default)]
    pub std_error: Option<f64>,
    /// The team to root for, or `None` when the swing is within noise.
    pub root_for: Option<String>,
    /// The second opinions under which a clear swing doesn't point the same
    /// way (`docs/rooting-json.md`). Missing in older files, whose picks are
    /// shown as firm.
    #[serde(default)]
    pub flips_under: Vec<String>,
    /// How much the game matters: `matters`, `small`, `negligible` or
    /// `none`. Missing in older files.
    #[serde(default)]
    pub tier: String,
    /// The plain-language explanation of the verdict. Missing in older files.
    #[serde(default)]
    pub why: Vec<String>,
}

impl Game {
    /// Where the win chance comes from, as the page says it (BEAR-007), or
    /// `None` for an older guide that doesn't say.
    pub fn odds_source_label(&self) -> Option<&'static str> {
        match self.odds_source.as_deref() {
            Some("line") => Some("betting line"),
            Some("elo") => Some("Elo, no line yet"),
            _ => None,
        }
    }
}

impl Swing {
    /// The verdict against another "doesn't matter" `line`, for an A/B arm
    /// (`docs/plans/2026-11-fan-feedback.md`): the team to root for and the
    /// tier, by the CLI's rule ([`tier_against`], and a pick needs a swing
    /// more than two standard errors from zero and a tier of matters or
    /// small). A game that can't matter, or a file without `std_error`,
    /// keeps the published verdict. Only for the Super Bowl and playoff
    /// goals; the NFC North goal has no line.
    pub fn verdict_at(&self, game: &Game, line: f64) -> (Option<String>, Tier) {
        let published = Tier::from_name(&self.tier).unwrap_or(Tier::Negligible);
        let std_error = match self.std_error {
            Some(std_error) if published != Tier::None => std_error,
            _ => return (self.root_for.clone(), published),
        };
        let tier = tier_against(self.swing, std_error, line);
        let clear = self.swing.abs() > 2.0 * std_error;
        let root = match tier {
            Tier::Matters | Tier::Small if clear => Some(if self.swing > 0.0 {
                game.home.clone()
            } else {
                game.away.clone()
            }),
            _ => None,
        };
        (root, tier)
    }
}

impl Swing {
    /// The line that marks a pick on this swing as a lean, or `None` when
    /// it held under every second opinion (or the file ran none).
    pub fn lean(&self) -> Option<String> {
        let flips: Vec<Setting> = self
            .flips_under
            .iter()
            .filter_map(|name| Setting::from_name(name))
            .collect();
        lean_line(&flips)
    }
}

/// The verdict pill for a pick: firm, or a lean when its direction didn't
/// hold under every second opinion.
pub use bear_down_core::words::schedule::{no_pick_label, pick_label};

/// What the rankings optimize.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Goal {
    /// The guide's team winning the Super Bowl (decision 0002).
    #[default]
    SuperBowl,
    /// The guide's team making the playoffs (Jim, 2026-11-26).
    Playoffs,
    /// All four NFC North teams reaching the divisional round (decision 0007).
    NfcNorth,
}

impl Goal {
    pub fn swing(self, game: &Game) -> &Swing {
        match self {
            Goal::SuperBowl => &game.champion,
            Goal::Playoffs => &game.playoffs,
            Goal::NfcNorth => &game.nfc_north,
        }
    }

    /// The label after a swing, as in "+1.8% Super Bowl odds".
    /// The game's verdict for this goal against a "doesn't matter" `line`:
    /// the team to root for and the tier. The NFC North goal has no line, so
    /// it keeps the published verdict.
    pub fn verdict(self, game: &Game, line: f64) -> (Option<String>, Tier) {
        let swing = self.swing(game);
        match self {
            Goal::NfcNorth => (
                swing.root_for.clone(),
                Tier::from_name(&swing.tier).unwrap_or(Tier::Negligible),
            ),
            Goal::SuperBowl | Goal::Playoffs => swing.verdict_at(game, line),
        }
    }

    /// What the games are ranked for, as in "the Bears' Super Bowl chances".
    pub fn chances(self, nick: &str) -> String {
        match self {
            Goal::SuperBowl => format!("the {nick}' Super Bowl chances"),
            Goal::Playoffs => format!("the {nick}' playoff chances"),
            Goal::NfcNorth => "all four NFC North teams reaching the divisional round".to_string(),
        }
    }

    /// Who a pick for this goal helps.
    pub fn whom(self, nick: &str) -> String {
        match self {
            Goal::SuperBowl | Goal::Playoffs => format!("the {nick}"),
            Goal::NfcNorth => "the NFC North teams".to_string(),
        }
    }

    pub fn odds_label(self) -> &'static str {
        match self {
            Goal::SuperBowl => "Super Bowl odds",
            Goal::Playoffs => "playoff odds",
            Goal::NfcNorth => "NFC North odds",
        }
    }
}

impl Rooting {
    pub fn parse(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("rooting.json is not valid: {e}"))
    }

    /// The week's games, biggest swing for `goal` first. Ties keep schedule
    /// order.
    pub fn ranked(&self, goal: Goal) -> Vec<&Game> {
        let mut games: Vec<&Game> = self.games.iter().collect();
        games.sort_by(|a, b| {
            let (a, b) = (goal.swing(a).swing.abs(), goal.swing(b).swing.abs());
            b.total_cmp(&a)
        });
        games
    }

    /// Puts the games that count toward a magic number first, then those that
    /// move strength of victory only, each part in
    /// the order it had: what is certain goes before any estimate (decision
    /// 0024).
    pub fn rules_first(&self, games: &mut [&Game], goal: Goal) {
        games.sort_by_key(|game| match self.by_rules(&game.id, goal) {
            Some(side) if side.counts() => 0,
            Some(_) => 1,
            None => 2,
        });
    }

    /// True when the guide's team can no longer make the playoffs, or, in
    /// the playoffs, has been knocked out: by the rules where the guide
    /// says so, and only then by the simulated seasons.
    pub fn eliminated(&self) -> bool {
        if let Some(out) = self.clinch.as_ref().and_then(|c| c.out("playoffs")) {
            return out;
        }
        self.focus.odds.playoffs <= 0.0 || (self.round.is_some() && self.focus.odds.champion <= 0.0)
    }

    /// True when the guide's team is in the playoffs for certain.
    pub fn playoffs_clinched(&self) -> bool {
        self.clinch.as_ref().is_some_and(|c| c.clinched("playoffs"))
    }

    /// The side the rules alone take in game `id`. They speak for the
    /// guide's team, so not on the NFC North goal, which is about all four.
    pub fn by_rules(&self, id: &str, goal: Goal) -> Option<&crate::clinch::Move> {
        let clinch = self.clinch.as_ref().filter(|_| goal != Goal::NfcNorth)?;
        clinch.side(id)
    }

    /// What the rules prove of game `id` when they take no side in it.
    pub fn no_side(&self, game: &Game, goal: Goal) -> Option<crate::pick_words::NoSide> {
        let clinch = self.clinch.as_ref().filter(|_| goal != Goal::NfcNorth)?;
        clinch.no_side(&game.id)
    }

    /// Whether `game` is the guide's team's own.
    pub fn own(&self, game: &Game) -> bool {
        game.home == self.team || game.away == self.team
    }

    /// Whether the guide's team plays in the NFC North, so the NFC North
    /// goal (decision 0007) is offered.
    pub fn nfc_north_team(&self) -> bool {
        bear_down_core::is_nfc_north(&self.team)
    }

    /// The heading under the team's record: "Wild card round, 2026 season"
    /// in the playoffs, "Week 13, 2026 season" before them.
    pub fn when(&self) -> String {
        let round = match self.round.as_deref() {
            Some("wild_card") => Some("Wild card round"),
            Some("divisional") => Some("Divisional round"),
            Some("conference") => Some("Conference championships"),
            Some("super_bowl") => Some("Super Bowl"),
            _ => None,
        };
        match (round, self.week) {
            (Some(round), _) => format!("{round}, {} season", self.season),
            (None, Some(week)) => format!("Week {week}, {} season", self.season),
            (None, None) => format!("{} season", self.season),
        }
    }

    /// The goals worth a tab this week. In the playoffs the team is in or
    /// out already, so "Make the playoffs" goes, and after the wild card
    /// round the NFC North goal is decided too. The NFC North goal is only
    /// for an NFC North team's guide (decision 0011).
    pub fn goals(&self) -> Vec<Goal> {
        let mut goals = match self.round.as_deref() {
            None => vec![Goal::SuperBowl, Goal::Playoffs, Goal::NfcNorth],
            Some("wild_card") => vec![Goal::SuperBowl, Goal::NfcNorth],
            Some(_) => vec![Goal::SuperBowl],
        };
        if !self.nfc_north_team() {
            goals.retain(|goal| *goal != Goal::NfcNorth);
        }
        // Once a spot is certain no game can change it.
        if self.playoffs_clinched() {
            goals.retain(|goal| *goal != Goal::Playoffs);
        }
        goals
    }

    /// `goal` when this guide offers it ([`Rooting::goals`]), or the Super
    /// Bowl goal: the tab a goal picked on another guide or week shows here.
    pub fn offered(&self, goal: Goal) -> Goal {
        if self.goals().contains(&goal) {
            goal
        } else {
            Goal::default()
        }
    }
}

impl Record {
    /// "8-4" or "8-3-1".
    pub fn display(&self) -> String {
        if self.ties == 0 {
            format!("{}-{}", self.wins, self.losses)
        } else {
            format!("{}-{}-{}", self.wins, self.losses, self.ties)
        }
    }
}

/// A probability as a percentage, with more decimals as it gets smaller so
/// tiny NFC North odds still show (decision 0007); shared with the app and
/// the prerendered pages.
pub use bear_down_core::words::percent;

/// What `team` winning does to the odds, from a swing measured as home win
/// minus away win.
pub fn swing_for(team: &str, home: &str, swing: f64) -> f64 {
    if team == home { swing } else { -swing }
}

/// A change in odds with its sign: "+1.4%" or "\u{2212}1.4%" (a real minus,
/// which screen readers say as "minus").
pub fn signed_percent(change: f64) -> String {
    let sign = if change < 0.0 { '\u{2212}' } else { '+' };
    format!("{sign}{}", percent(change.abs()))
}

/// `archive/index.json`: the past weeks whose guides the site has rebuilt
/// ([archive plan](../../docs/plans/2026-11-archive.md)). Each week's guide
/// is `archive/<season>-week-<nn>.json`, in the `rooting.json` format.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct ArchiveIndex {
    pub weeks: Vec<ArchiveWeek>,
}

/// One past week in the archive.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ArchiveWeek {
    pub season: u16,
    pub week: u8,
}

impl ArchiveIndex {
    pub fn parse(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("archive/index.json is not valid: {e}"))
    }

    /// The weeks to offer, newest first, once each, leaving out `current`
    /// (the week the live guide shows).
    pub fn newest_first(&self, current: Option<ArchiveWeek>) -> Vec<ArchiveWeek> {
        let mut weeks: Vec<ArchiveWeek> = self
            .weeks
            .iter()
            .copied()
            .filter(|week| Some(*week) != current)
            .collect();
        weeks.sort_unstable_by(|a, b| b.cmp(a));
        weeks.dedup();
        weeks
    }
}

impl ArchiveWeek {
    /// `team`'s guide for the week: `/archive/2026-week-07.json` for the
    /// Bears, as before every team had one, and
    /// `/archive/teams/DET/2026-week-07.json` for every other team.
    pub fn path(self, team: &str) -> String {
        let file = format!("{}-week-{:02}.json", self.season, self.week);
        if team == bear_down_core::BEARS {
            format!("/archive/{file}")
        } else {
            format!("/archive/teams/{team}/{file}")
        }
    }

    /// The picker's value for the week, as in `2026-07`.
    pub fn value(self) -> String {
        format!("{}-{:02}", self.season, self.week)
    }

    /// The week a picker value names; `None` for anything else, such as
    /// the empty "this week" value.
    pub fn from_value(value: &str) -> Option<Self> {
        let (season, week) = value.split_once('-')?;
        Some(Self {
            season: season.parse().ok()?,
            week: week.parse().ok().filter(|week| *week >= 1)?,
        })
    }

    /// "Week 7, 2026 season".
    pub fn label(self) -> String {
        format!("Week {}, {} season", self.week, self.season)
    }
}

impl Rooting {
    /// The week this guide is for, as an archive entry; `None` once the
    /// regular season is over.
    pub fn archive_week(&self) -> Option<ArchiveWeek> {
        self.week.map(|week| ArchiveWeek {
            season: self.season,
            week,
        })
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../public/rooting.json");

    #[test]
    fn parses_the_sample() {
        let r = Rooting::parse(SAMPLE).expect("sample parses");
        assert!(!r.games.is_empty());
        // At most one Bears game is left in a week (none once it's played).
        assert!(
            r.games
                .iter()
                .filter(|g| g.home == "CHI" || g.away == "CHI")
                .count()
                <= 1
        );
    }

    #[test]
    fn sample_swings_are_consistent() {
        let r = Rooting::parse(SAMPLE).expect("sample parses");
        for g in &r.games {
            for s in [&g.champion, &g.playoffs, &g.nfc_north] {
                assert!(
                    (s.if_home_wins - s.if_away_wins - s.swing).abs() < 1e-9,
                    "{}",
                    g.id
                );
                if let Some(team) = &s.root_for {
                    let favored = if s.swing > 0.0 { &g.home } else { &g.away };
                    assert_eq!(team, favored, "{}", g.id);
                }
            }
        }
    }

    #[test]
    fn ranks_by_absolute_swing_for_the_goal() {
        let r = Rooting::parse(SAMPLE).expect("sample parses");
        for goal in [Goal::SuperBowl, Goal::Playoffs, Goal::NfcNorth] {
            let swings: Vec<f64> = r
                .ranked(goal)
                .iter()
                .map(|g| goal.swing(g).swing.abs())
                .collect();
            assert!(swings.windows(2).all(|w| w[0] >= w[1]), "{goal:?}");
        }
        // The Bears' own game, while it's still to play, leads the Super
        // Bowl and playoff rankings.
        if r.games.iter().any(|g| g.home == "CHI" || g.away == "CHI") {
            for goal in [Goal::SuperBowl, Goal::Playoffs] {
                let top = r.ranked(goal)[0];
                assert!(top.home == "CHI" || top.away == "CHI", "{goal:?}");
            }
        }
    }

    #[test]
    fn verdicts_at_the_cli_line_match_the_published_ones() {
        let rooting = match Rooting::parse(SAMPLE) {
            Ok(rooting) => rooting,
            Err(error) => panic!("sample should parse: {error}"),
        };
        let line = bear_down_core::NEGLIGIBLE_SWING;
        for game in &rooting.games {
            for swing in [&game.champion, &game.playoffs] {
                assert!(swing.std_error.is_some(), "{} has no std_error", game.id);
                let (root, tier) = swing.verdict_at(game, line);
                assert_eq!(root, swing.root_for, "{}", game.id);
                assert_eq!(tier.name(), swing.tier, "{}", game.id);
            }
        }
    }

    #[test]
    fn a_lower_line_turns_small_swings_into_picks() {
        let first = match Rooting::parse(SAMPLE) {
            Ok(rooting) => rooting.games[0].clone(),
            Err(error) => panic!("sample should parse: {error}"),
        };
        let game = |swing: f64, std_error: f64| Game {
            champion: Swing {
                if_home_wins: 0.0,
                if_away_wins: 0.0,
                swing,
                std_error: Some(std_error),
                root_for: None,
                flips_under: Vec::new(),
                tier: "negligible".to_string(),
                why: Vec::new(),
            },
            ..first.clone()
        };
        // 0.03 points with a 0.002-point standard error: under 0.05, over 0.02.
        let small = game(-0.0003, 0.00002);
        assert_eq!(
            small.champion.verdict_at(&small, 0.0005),
            (None, Tier::Negligible)
        );
        assert_eq!(
            small.champion.verdict_at(&small, 0.0002),
            (Some(small.away.clone()), Tier::Matters)
        );
        // A game that can't matter stays that way at any line.
        let mut closed = game(0.0, 0.0);
        closed.champion.tier = "none".to_string();
        assert_eq!(closed.champion.verdict_at(&closed, 0.0), (None, Tier::None));
    }

    #[test]
    fn each_game_says_where_its_win_chance_comes_from() {
        let mut game = match Rooting::parse(SAMPLE) {
            Ok(rooting) => rooting.games[0].clone(),
            Err(error) => panic!("sample should parse: {error}"),
        };
        assert_eq!(game.odds_source_label(), Some("betting line"));
        game.odds_source = Some("elo".to_string());
        assert_eq!(game.odds_source_label(), Some("Elo, no line yet"));
        game.odds_source = None;
        assert_eq!(game.odds_source_label(), None);
    }

    #[test]
    fn no_pick_labels_follow_the_tier() {
        let swing = |tier: &str| Swing {
            if_home_wins: 0.5,
            if_away_wins: 0.5,
            swing: 0.0,
            std_error: None,
            root_for: None,
            flips_under: Vec::new(),
            tier: tier.to_string(),
            why: Vec::new(),
        };
        let first = match Rooting::parse(SAMPLE) {
            Ok(rooting) => rooting.games[0].clone(),
            Err(error) => panic!("sample should parse: {error}"),
        };
        let label = |tier: &str| no_pick_label(swing(tier).verdict_at(&first, 0.0005).1);
        assert_eq!(label("none"), "Can't matter");
        assert_eq!(label("small"), "Too close to call");
        assert_eq!(label("negligible"), "Doesn't matter");
        // Older files have no tier.
        assert_eq!(label(""), "Doesn't matter");
    }

    #[test]
    fn a_pick_whose_direction_flips_is_a_lean() {
        let first = match Rooting::parse(SAMPLE) {
            Ok(rooting) => rooting.games[0].clone(),
            Err(error) => panic!("sample should parse: {error}"),
        };
        let mut swing = first.champion.clone();
        swing.flips_under = Vec::new();
        assert_eq!(swing.lean(), None);
        assert_eq!(
            pick_label("Packers", swing.lean().is_some()),
            "Root for the Packers"
        );
        swing.flips_under = vec!["shakier_teams".to_string(), "unknown".to_string()];
        let lean = swing.lean().unwrap_or_default();
        assert!(lean.starts_with("A lean, not a firm pick"), "{lean}");
        assert_eq!(
            pick_label("Packers", swing.lean().is_some()),
            "Probably the Packers"
        );
    }

    #[test]
    fn sample_leans_are_never_firm() {
        let rooting = match Rooting::parse(SAMPLE) {
            Ok(rooting) => rooting,
            Err(error) => panic!("sample should parse: {error}"),
        };
        for game in &rooting.games {
            for swing in [&game.champion, &game.playoffs, &game.nfc_north] {
                if swing.root_for.is_some() && !swing.flips_under.is_empty() {
                    let why = swing.why.first().map_or("", String::as_str);
                    assert!(
                        why.starts_with("A lean, not a firm pick"),
                        "{}: {why}",
                        game.id
                    );
                }
            }
        }
    }

    #[test]
    fn formats_percentages() {
        assert_eq!(percent(0.0), "0%");
        assert_eq!(percent(0.42), "42%");
        assert_eq!(percent(0.018), "1.8%");
        assert_eq!(percent(0.0042), "0.42%");
        assert_eq!(percent(0.00042), "0.042%");
        assert_eq!(percent(0.000_000_1), "<0.001%");
        assert_eq!(signed_percent(0.014), "+1.4%");
        assert_eq!(signed_percent(-0.014), "\u{2212}1.4%");
        // Seahawks at home, playoff swing -0.014: a Seahawks win costs 1.4 points.
        assert_eq!(swing_for("SEA", "SEA", -0.014), -0.014);
        assert_eq!(swing_for("SF", "SEA", -0.014), 0.014);
    }

    #[test]
    fn formats_records() {
        let r = Record {
            wins: 8,
            losses: 3,
            ties: 1,
        };
        assert_eq!(r.display(), "8-3-1");
        assert_eq!(Record { ties: 0, ..r }.display(), "8-3");
    }

    #[test]
    fn the_banner_is_read_from_the_file() {
        let mut rooting = match Rooting::parse(SAMPLE) {
            Ok(rooting) => rooting,
            Err(error) => panic!("sample should parse: {error}"),
        };
        let banner = rooting.banner.take();
        assert_eq!(
            banner.as_ref().map(|b| b.headline.as_str()),
            Some("Bears win! Chicago 39, Lions 35.")
        );
        assert!(banner.is_some_and(|b| !b.lines.is_empty()));
        // No banner after a loss (null), or in an older file (missing).
        let mut json: serde_json::Value = match serde_json::from_str(SAMPLE) {
            Ok(json) => json,
            Err(error) => panic!("sample is JSON: {error}"),
        };
        json["banner"] = serde_json::Value::Null;
        assert_eq!(
            Rooting::parse(&json.to_string()).map(|r| r.banner),
            Ok(None)
        );
        if let Some(fields) = json.as_object_mut() {
            fields.remove("banner");
        }
        assert_eq!(
            Rooting::parse(&json.to_string()).map(|r| r.banner),
            Ok(None)
        );
    }

    #[test]
    fn eliminated_when_playoff_odds_are_zero() {
        let mut r = match Rooting::parse(SAMPLE) {
            Ok(rooting) => rooting,
            Err(error) => panic!("sample should parse: {error}"),
        };
        assert!(!r.eliminated());
        r.focus.odds.playoffs = 0.0;
        assert!(r.eliminated());
    }

    #[test]
    fn a_guide_names_its_team_and_older_files_are_the_bears() {
        let r = match Rooting::parse(SAMPLE) {
            Ok(rooting) => rooting,
            Err(error) => panic!("sample should parse: {error}"),
        };
        assert_eq!(r.team, "CHI");
        assert!(r.nfc_north_team());
        // An older file: no `team`, and `bears` for the team's odds.
        let mut json: serde_json::Value = match serde_json::from_str(SAMPLE) {
            Ok(json) => json,
            Err(error) => panic!("sample is JSON: {error}"),
        };
        if let Some(fields) = json.as_object_mut() {
            fields.remove("team");
            if let Some(focus) = fields.remove("focus") {
                fields.insert("bears".to_string(), focus);
            }
        }
        let older = Rooting::parse(&json.to_string());
        assert_eq!(older.as_ref().map(|r| r.team.as_str()), Ok("CHI"));
        assert_eq!(older.map(|r| r.focus), Ok(r.focus.clone()));
        json["team"] = "KC".into();
        let chiefs = Rooting::parse(&json.to_string());
        assert_eq!(chiefs.map(|r| r.nfc_north_team()), Ok(false));
    }

    const WILD_CARD: &str = include_str!("../tests/fixtures/rooting-wild-card.json");

    #[test]
    fn a_playoff_round_names_itself_and_drops_decided_goals() {
        let r = Rooting::parse(WILD_CARD).expect("wild card fixture parses");
        assert_eq!(r.round.as_deref(), Some("wild_card"));
        assert_eq!(r.when(), "Wild card round, 2020 season");
        assert_eq!(r.goals(), vec![Goal::SuperBowl, Goal::NfcNorth]);
        assert!(!r.eliminated());
        let mut later = r.clone();
        later.round = Some("divisional".to_string());
        assert_eq!(later.when(), "Divisional round, 2020 season");
        assert_eq!(later.goals(), vec![Goal::SuperBowl]);
        // A goal picked earlier shows here only while it is still offered.
        assert_eq!(r.offered(Goal::NfcNorth), Goal::NfcNorth);
        assert_eq!(r.offered(Goal::Playoffs), Goal::SuperBowl);
        assert_eq!(later.offered(Goal::NfcNorth), Goal::SuperBowl);
        // Knocked out: in the playoffs, but no Super Bowl chance left.
        later.focus.odds.champion = 0.0;
        assert!(later.eliminated());
    }

    #[test]
    fn the_regular_season_keeps_every_goal() {
        let r = Rooting::parse(SAMPLE).expect("sample parses");
        assert_eq!(r.round, None);
        assert!(r.when().starts_with("Week "));
        assert_eq!(
            r.goals(),
            vec![Goal::SuperBowl, Goal::Playoffs, Goal::NfcNorth]
        );
    }

    #[test]
    fn archive_weeks_are_offered_newest_first_without_the_current_one() {
        let index = match ArchiveIndex::parse(
            r#"{"weeks":[{"season":2026,"week":2},{"season":2026,"week":11},{"season":2025,"week":18},{"season":2026,"week":2},{"season":2026,"week":12}]}"#,
        ) {
            Ok(index) => index,
            Err(error) => panic!("index should parse: {error}"),
        };
        let week = |season, week| ArchiveWeek { season, week };
        assert_eq!(
            index.newest_first(Some(week(2026, 12))),
            vec![week(2026, 11), week(2026, 2), week(2025, 18)]
        );
        assert_eq!(index.newest_first(None).len(), 4);
        assert!(ArchiveIndex::parse("<!doctype html>").is_err());
    }

    #[test]
    fn archive_weeks_name_their_files_and_picker_values() {
        let week = ArchiveWeek {
            season: 2026,
            week: 7,
        };
        assert_eq!(week.path("CHI"), "/archive/2026-week-07.json");
        assert_eq!(week.path("DET"), "/archive/teams/DET/2026-week-07.json");
        assert_eq!(week.value(), "2026-07");
        assert_eq!(week.label(), "Week 7, 2026 season");
        assert_eq!(ArchiveWeek::from_value("2026-07"), Some(week));
        assert_eq!(ArchiveWeek::from_value(""), None);
        assert_eq!(ArchiveWeek::from_value("2026-00"), None);
        assert_eq!(ArchiveWeek::from_value("week"), None);
        let rooting = match Rooting::parse(SAMPLE) {
            Ok(rooting) => rooting,
            Err(error) => panic!("sample should parse: {error}"),
        };
        assert_eq!(
            rooting.archive_week(),
            Some(ArchiveWeek {
                season: 2026,
                week: 12
            })
        );
    }
}
