//! The `rooting.json` model the `cli` writes, and the pure logic the page
//! uses to rank and describe games. Probabilities are 0..1 floats and teams
//! are nflverse abbreviations.

use bear_down_core::{Setting, Tier, lean_line, tier_against};
use serde::Deserialize;

use crate::after_final::after_more_results;
use crate::pick_words::NoSide;
use crate::proven_picks::{Answer, Proven};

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
    /// What the calculator settled of the week's games (decision 0027).
    /// Missing in older files, in the playoffs and right after a final.
    #[serde(default)]
    pub proven: Option<Proven>,
    /// The same from before the week's first game, for the finished games
    /// in `played`. Missing until a game of the week has finished; a past
    /// week's `proven` is from before its week already.
    #[serde(default)]
    pub proven_before: Option<Proven>,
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
    /// The day of the win; missing in older files.
    #[serde(default)]
    pub gameday: Option<String>,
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
    /// Only the live estimates read it; no page shows it (decision 0028).
    pub home_win_probability: f64,
    pub champion: Swing,
    pub playoffs: Swing,
    /// The betting line as the home team's expected margin. Only the live
    /// estimates read it; no page shows it (decision 0028). Missing when
    /// there is none, and in older files.
    #[serde(default)]
    pub spread_line: Option<f64>,
    /// Who shows the game. Missing when no broadcast file covers the season,
    /// and in older files and archived weeks.
    #[serde(default)]
    pub tv: Option<crate::week_ahead::Tv>,
    /// How it ended, in a past week's guide only
    /// (`cli/src/archive/scores.rs`); missing from archives built before
    /// they had it.
    #[serde(default)]
    pub final_score: Option<FinalScore>,
}

/// A past week's final score.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub struct FinalScore {
    pub away: u16,
    pub home: u16,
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

impl Swing {
    /// The verdict against another "doesn't matter" `line`, for an A/B arm
    /// (`docs/plans/2026-11-fan-feedback.md`): the team to root for and the
    /// tier, by the CLI's rule ([`tier_against`], and a pick needs a swing
    /// more than two standard errors from zero and a tier of matters or
    /// small). A game that can't matter, or a file without `std_error`,
    /// keeps the published verdict.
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

impl Rooting {
    pub fn parse(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("rooting.json is not valid: {e}"))
    }

    /// A past week's guide with its finished games among [`Self::played`], as
    /// Schedule shows them, each with the verdict from before the week.
    pub fn with_finals(mut self) -> Self {
        // A past week's guide, the only kind with final scores on its
        // games, is worked out from the results before it.
        let past = self.games.iter().any(|game| game.final_score.is_some());
        if self.proven_before.is_none() && past {
            self.proven_before = self.proven.clone();
        }
        let (over, open): (Vec<Game>, Vec<Game>) = std::mem::take(&mut self.games)
            .into_iter()
            .partition(|game| game.final_score.is_some());
        self.games = open;
        let clinch = self.clinch.as_ref();
        self.played.extend(over.into_iter().filter_map(|game| {
            let score = game.final_score?;
            let by_rules = clinch.and_then(|clinch| clinch.side(&game.id));
            Some(crate::week_final::Played {
                by_rules: by_rules.map(|side| side.root_for.clone()),
                id: game.id,
                gameday: game.gameday,
                gametime: game.gametime,
                away: game.away,
                home: game.home,
                away_score: score.away,
                home_score: score.home,
                champion: crate::week_final::Verdict {
                    root_for: game.champion.root_for,
                    tier: game.champion.tier,
                    swing: game.champion.swing,
                },
                tv: game.tv,
            })
        }));
        self
    }

    /// The week's games, biggest Super Bowl swing first (decision 0002).
    /// Ties keep schedule order.
    pub fn ranked(&self) -> Vec<&Game> {
        let mut games: Vec<&Game> = self.games.iter().collect();
        games.sort_by(|a, b| {
            let (a, b) = (a.champion.swing.abs(), b.champion.swing.abs());
            b.total_cmp(&a)
        });
        games
    }

    /// Puts the games that count toward a magic number first, then those that
    /// move strength of victory only, each part in
    /// the order it had: what is certain goes before any estimate (decision
    /// 0024).
    pub fn rules_first(&self, games: &mut [&Game]) {
        games.sort_by_key(|game| match self.by_rules(&game.id) {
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

    /// The side the rules alone take in game `id`.
    pub fn by_rules(&self, id: &str) -> Option<&crate::clinch::Move> {
        self.clinch.as_ref()?.side(id)
    }

    /// What the calculator says of `game`; `None` where the estimates pick.
    pub fn answer(&self, game: &Game) -> Option<Answer> {
        self.proven.as_ref()?.answer(&game.id, self.own(game))
    }

    /// What the calculator said of the finished `game` before its week's
    /// first game; `None` where the estimate of then is all there is.
    pub fn said_before(&self, game: &crate::week_final::Played) -> Option<Answer> {
        let own = game.home == self.team || game.away == self.team;
        self.proven_before.as_ref()?.answer(&game.id, own)
    }

    /// Whether the rules take the calculator's side in `game`, but only for
    /// strength of victory.
    pub fn tiebreaker_only(&self, game: &Game) -> bool {
        match (self.answer(game), self.by_rules(&game.id)) {
            (Some(Answer::Side(side)), Some(rule)) => {
                side.root_for == rule.root_for && rule.decided_by == "strength"
            }
            _ => false,
        }
    }

    /// Whether `game` is proven unable to change the seed.
    pub fn cannot_matter(&self, game: &Game) -> bool {
        match self.answer(game) {
            Some(answer) => answer == Answer::CannotMatter,
            None => self.no_side(game) == Some(NoSide::CannotMatter) && !self.own(game),
        }
    }

    /// This guide, worked out right after a final and so without the
    /// calculator, with what `before` proved of the same week and still
    /// holds.
    pub fn with_proven_from(mut self, before: &Rooting) -> Self {
        let same = (&self.team, self.season, self.week, &self.round)
            == (&before.team, before.season, before.week, &before.round);
        if self.proven.is_none() && same {
            let left: Vec<&str> = self.games.iter().map(|game| game.id.as_str()).collect();
            let proven = before.proven.as_ref();
            self.proven = proven.map(|proven| after_more_results(proven, &left));
        }
        // What was proven before the week's first game stays as it was. A
        // guide from before any final has it as `proven`.
        if self.proven_before.is_none() && same {
            let first = before.played.is_empty();
            let kept = before.proven_before.as_ref();
            self.proven_before = kept.or(before.proven.as_ref().filter(|_| first)).cloned();
        }
        self
    }

    /// What the rules prove of game `id` when they take no side in it.
    pub fn no_side(&self, game: &Game) -> Option<NoSide> {
        self.clinch.as_ref()?.no_side(&game.id)
    }

    /// Whether `game` is the guide's team's own.
    pub fn own(&self, game: &Game) -> bool {
        game.home == self.team || game.away == self.team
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
/// tiny odds still show; shared with the app and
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
/// ([archive plan](../../docs/plans/2026-11-archive.md)), and
/// `ahead/index.json`, the weeks still to come. Each week's guide
/// is `<season>-week-<nn>.json` beside it, in the `rooting.json` format.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct ArchiveIndex {
    pub weeks: Vec<ArchiveWeek>,
}

/// One week of a season.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ArchiveWeek {
    pub season: u16,
    pub week: u8,
}

impl ArchiveIndex {
    pub fn parse(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("the list of weeks is not valid: {e}"))
    }
}

impl ArchiveWeek {
    /// `team`'s guide for the week: `/archive/2026-week-07.json` for the
    /// Bears, as before every team had one, and
    /// `/archive/teams/DET/2026-week-07.json` for every other team.
    pub fn path(self, team: &str) -> String {
        self.path_in("archive", team)
    }

    /// `team`'s guide for a week still to come, as [`Self::path`]:
    /// `/ahead/2026-week-17.json`.
    pub fn ahead_path(self, team: &str) -> String {
        self.path_in("ahead", team)
    }

    fn path_in(self, folder: &str, team: &str) -> String {
        let file = format!("{}-week-{:02}.json", self.season, self.week);
        if team == bear_down_core::BEARS {
            format!("/{folder}/{file}")
        } else {
            format!("/{folder}/teams/{team}/{file}")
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
            for s in [&g.champion, &g.playoffs] {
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
    fn ranks_by_absolute_super_bowl_swing() {
        let r = Rooting::parse(SAMPLE).expect("sample parses");
        let ranked = r.ranked();
        assert!(
            ranked
                .windows(2)
                .all(|w| w[0].champion.swing.abs() >= w[1].champion.swing.abs())
        );
        // The Bears' own game, while it's still to play, comes first.
        if r.games.iter().any(|g| r.own(g)) {
            assert!(r.own(ranked[0]));
        }
    }

    /// Guides made before NFC North mode went (decision 0025, point 3) still
    /// carry its numbers; the page reads past them.
    #[test]
    fn a_guide_with_the_old_nfc_north_numbers_still_reads() {
        let mut json: serde_json::Value = serde_json::from_str(SAMPLE).expect("sample is JSON");
        json["nfc_north_divisional"] = 0.01.into();
        for game in json["games"].as_array_mut().expect("games") {
            game["nfc_north"] = game["champion"].clone();
        }
        assert_eq!(Rooting::parse(&json.to_string()), Rooting::parse(SAMPLE));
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
            for swing in [&game.champion, &game.playoffs] {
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
        assert_eq!(chiefs.map(|r| r.team), Ok("KC".to_string()));
    }

    const WILD_CARD: &str = include_str!("../tests/fixtures/rooting-wild-card.json");

    #[test]
    fn a_playoff_round_names_itself() {
        let r = Rooting::parse(WILD_CARD).expect("wild card fixture parses");
        assert_eq!(r.round.as_deref(), Some("wild_card"));
        assert_eq!(r.when(), "Wild card round, 2020 season");
        assert!(!r.eliminated());
        let mut later = r.clone();
        later.round = Some("divisional".to_string());
        assert_eq!(later.when(), "Divisional round, 2020 season");
        // Knocked out: in the playoffs, but no Super Bowl chance left.
        later.focus.odds.champion = 0.0;
        assert!(later.eliminated());
    }

    #[test]
    fn the_regular_season_names_its_week() {
        let r = Rooting::parse(SAMPLE).expect("sample parses");
        assert_eq!(r.round, None);
        assert!(r.when().starts_with("Week "));
    }

    #[test]
    fn archive_weeks_name_their_files_and_picker_values() {
        let week = ArchiveWeek {
            season: 2026,
            week: 7,
        };
        assert_eq!(week.path("CHI"), "/archive/2026-week-07.json");
        assert_eq!(week.path("DET"), "/archive/teams/DET/2026-week-07.json");
        assert_eq!(week.ahead_path("CHI"), "/ahead/2026-week-07.json");
        assert_eq!(week.ahead_path("DET"), "/ahead/teams/DET/2026-week-07.json");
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

    fn proven_side(id: &str) -> Proven {
        serde_json::from_value(serde_json::json!({
            "version": "4.0",
            "sides": [{"id": id, "root_for": "BUF", "by": "curve", "swing": 9}]
        }))
        .unwrap_or_default()
    }

    /// The estimate and the proven side can differ; the finished game then
    /// goes by the proven one.
    #[test]
    fn a_past_weeks_final_has_the_side_proven_before_its_week() {
        let mut past = Rooting::parse(SAMPLE).expect("sample parses");
        let id = past.games[0].id.clone();
        past.games[0].final_score = Some(FinalScore { away: 27, home: 20 });
        past.proven = Some(proven_side(&id));
        let week = past.clone().with_finals();
        assert_eq!(week.played.len(), 1);
        let said = week.said_before(&week.played[0]);
        assert!(
            matches!(&said, Some(Answer::Side(side)) if side.root_for == "BUF"),
            "{said:?}"
        );
        // A guide without it, or of the week being played, keeps the estimate.
        past.proven = None;
        let week = past.clone().with_finals();
        assert_eq!(week.said_before(&week.played[0]), None);
        let mut now = Rooting::parse(SAMPLE).expect("sample parses");
        now.proven = Some(proven_side(&id));
        assert_eq!(now.with_finals().proven_before, None);
    }

    #[test]
    fn a_past_weeks_final_has_the_side_the_rules_took_before_its_week() {
        let mut past = Rooting::parse(SAMPLE).expect("sample parses");
        let id = past.games[0].id.clone();
        for game in &mut past.games[..2] {
            game.final_score = Some(FinalScore { away: 27, home: 20 });
        }
        let clinch = serde_json::json!({"goals": [], "moves": [{
            "id": id, "root_for": "BUF", "line": "", "decided_by": "rules", "scenarios": []
        }]});
        past.clinch = Some(serde_json::from_value(clinch).expect("a section"));
        let week = past.with_finals();
        let sides: Vec<_> = week.played.iter().map(|g| g.by_rules.as_deref()).collect();
        assert_eq!(sides, [Some("BUF"), None]);
    }

    #[test]
    fn a_guide_right_after_a_final_keeps_what_was_proven_before_the_week() {
        let mut before = Rooting::parse(SAMPLE).expect("sample parses");
        let id = before.games[0].id.clone();
        before.proven = Some(proven_side(&id));
        let api = Rooting::parse(SAMPLE).expect("sample parses");
        // The week's first final: what the file before proved is from before
        // the week.
        let first = api.clone().with_proven_from(&before);
        assert_eq!(first.proven_before, before.proven);
        // Later in the week the file before says what was proven then.
        before.proven_before = Some(proven_side("another"));
        let later = api.with_proven_from(&before);
        assert_eq!(later.proven_before, before.proven_before);
    }
}
