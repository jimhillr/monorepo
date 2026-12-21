//! The published record (BEAR-016): what every guide on the live site said
//! at one build, read back from the site itself, so the record is what fans
//! were shown and never a rebuild. The live Worker stores one [`Entry`] per
//! build in Bear Down's own D1 database and serves them as JSON Lines
//! (bear_down decision 0016); `bear_down record score` scores them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{BEARS, Team};

/// One published build.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// The guides' `generated_at`, RFC 3339 UTC.
    pub published_at: String,
    /// The commit the site was deployed from, from its `/version.json`.
    pub commit: Option<String>,
    /// The model version the guides name ([`crate::MODEL_VERSION`]);
    /// `None` for guides built before they named one.
    pub model: Option<String>,
    /// The guides' inputs key (decision 0019 point 1): two builds with the
    /// same key published the same odds. `None` for guides built before
    /// they named one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inputs: Option<String>,
    /// The hash of the simulator's source the guides name, so the record
    /// can tell a simulator change from a new final. `None` for guides
    /// built before they named one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub simulator: Option<String>,
    /// How many seasons the guides simulated. `None` in entries recorded
    /// before the record kept it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub simulations: Option<u32>,
    pub season: u16,
    /// The guides' current week, a playoff round's week included.
    pub week: u8,
    /// The playoff round, or `None` in the regular season.
    pub round: Option<String>,
    /// Every team's season odds, by nflverse abbreviation.
    pub teams: BTreeMap<String, SeasonOdds>,
    /// The week's games still to be played, with their win chances.
    pub games: Vec<GameChance>,
}

/// A team's chance to make the playoffs and to win the Super Bowl.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SeasonOdds {
    pub playoffs: f64,
    pub champion: f64,
}

/// One game's published win chance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameChance {
    pub id: String,
    pub away: String,
    pub home: String,
    pub home_win_probability: f64,
    /// `line` or `elo`; `None` in guides older than the field.
    pub odds_source: Option<String>,
}

/// The parts of a published guide the record keeps. Anything else in the
/// file is ignored, so the record reads every guide version.
#[derive(Deserialize)]
struct Published {
    generated_at: String,
    season: u16,
    week: Option<u8>,
    #[serde(default)]
    round: Option<String>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    inputs: Option<String>,
    #[serde(default)]
    simulator: Option<String>,
    #[serde(default)]
    simulations: Option<u32>,
    #[serde(default = "bears")]
    team: String,
    #[serde(alias = "bears")]
    focus: Focus,
    games: Vec<GameChance>,
}

#[derive(Deserialize)]
struct Focus {
    odds: SeasonOdds,
}

fn bears() -> String {
    BEARS.to_string()
}

/// The path of a team's guide on the site (decision 0011).
pub fn guide_path(team: Team) -> String {
    if team.abbr() == BEARS {
        "/rooting.json".to_string()
    } else {
        format!("/teams/{}.json", team.abbr())
    }
}

/// When a guide was built (its `generated_at`), or `None` if it isn't a
/// guide. Cheap enough to check before reading the other 31.
pub fn published_at(guide: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Stamp {
        generated_at: String,
    }
    serde_json::from_str::<Stamp>(guide)
        .ok()
        .map(|stamp| stamp.generated_at)
}

/// `/version.json`'s commit (deploy/AGENTS.md), or `None` if unreadable.
pub fn commit(version_json: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Version {
        commit: String,
    }
    serde_json::from_str::<Version>(version_json)
        .ok()
        .map(|version| version.commit)
        .filter(|commit| !commit.is_empty())
}

/// The entry for one build from all 32 published guides, or `None` once
/// the season is over (no week to record). Refuses unless every team has a
/// guide and all of them come from the same build, so a half-read site is
/// never recorded.
///
/// # Errors
///
/// A guide that doesn't parse, a missing team, or guides from two builds.
pub fn from_guides(guides: &[String], commit: Option<String>) -> Result<Option<Entry>, String> {
    let mut published = Vec::with_capacity(guides.len());
    for text in guides {
        published.push(
            serde_json::from_str::<Published>(text)
                .map_err(|error| format!("a guide didn't parse: {error}"))?,
        );
    }
    let Some(first) = published.first() else {
        return Err("no guides".to_string());
    };
    let same_build = |guide: &Published| {
        guide.generated_at == first.generated_at
            && guide.season == first.season
            && guide.week == first.week
            && guide.inputs == first.inputs
    };
    if let Some(odd) = published.iter().find(|guide| !same_build(guide)) {
        return Err(format!(
            "{}'s guide is from another build ({}) than {}'s ({})",
            odd.team, odd.generated_at, first.team, first.generated_at
        ));
    }
    let teams: BTreeMap<String, SeasonOdds> = published
        .iter()
        .map(|guide| (guide.team.clone(), guide.focus.odds))
        .collect();
    let missing: Vec<&str> = Team::all()
        .map(Team::abbr)
        .filter(|abbr| !teams.contains_key(*abbr))
        .collect();
    if !missing.is_empty() {
        return Err(format!("no guide for {}", missing.join(", ")));
    }
    let Some(week) = first.week else {
        return Ok(None);
    };
    Ok(Some(Entry {
        published_at: first.generated_at.clone(),
        commit,
        model: first.model.clone(),
        inputs: first.inputs.clone(),
        simulator: first.simulator.clone(),
        simulations: first.simulations,
        season: first.season,
        week,
        round: first.round.clone(),
        teams,
        games: first.games.clone(),
    }))
}

/// Entries from JSON Lines, in the order given. A line that doesn't parse
/// is an error, since skipping it would hide a prediction.
///
/// # Errors
///
/// The number and error of the first line that isn't an entry.
pub fn parse_lines(text: &str) -> Result<Vec<Entry>, String> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(number, line)| {
            serde_json::from_str(line)
                .map_err(|error| format!("line {} isn't a record entry: {error}", number + 1))
        })
        .collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A guide for `team` as the site publishes it.
    pub fn guide(team: &str, generated_at: &str, week: Option<u8>) -> String {
        serde_json::json!({
            "generated_at": generated_at,
            "season": 2026,
            "week": week,
            "round": null,
            "simulations": 100,
            "model": "2026-12-05",
            "inputs": "0123456789abcdef0123456789abcdef",
            "simulator": "fedcba9876543210fedcba9876543210",
            "team": team,
            "focus": { "record": { "wins": 1, "losses": 0, "ties": 0 }, "odds": { "playoffs": 0.5, "champion": 0.03 } },
            "games": [{ "id": "2026_15_CHI_GB", "away": "CHI", "home": "GB", "home_win_probability": 0.6, "odds_source": "line", "extra": 1 }]
        })
        .to_string()
    }

    /// Every team's guide from one build.
    pub fn site(generated_at: &str, week: Option<u8>) -> Vec<String> {
        Team::all()
            .map(|team| guide(team.abbr(), generated_at, week))
            .collect()
    }

    fn entry(at: &str) -> Entry {
        match from_guides(&site(at, Some(15)), Some("abc".into())) {
            Ok(Some(entry)) => entry,
            other => panic!("week 15 should be recorded: {other:?}"),
        }
    }

    #[test]
    fn an_entry_keeps_every_team_and_game() {
        let entry = entry("2026-12-13T06:00:00Z");
        assert_eq!(entry.teams.len(), 32);
        assert_eq!(entry.week, 15);
        assert_eq!(entry.model.as_deref(), Some("2026-12-05"));
        assert_eq!(entry.commit.as_deref(), Some("abc"));
        assert_eq!(
            entry.inputs.as_deref(),
            Some("0123456789abcdef0123456789abcdef")
        );
        assert_eq!(
            entry.simulator.as_deref(),
            Some("fedcba9876543210fedcba9876543210")
        );
        assert_eq!(entry.simulations, Some(100));
        assert_eq!(entry.games.len(), 1);
        assert!((entry.games[0].home_win_probability - 0.6).abs() < 1e-12);
    }

    #[test]
    fn a_half_read_or_mixed_site_is_refused() {
        let mut guides = site("2026-12-13T06:00:00Z", Some(15));
        guides.pop();
        assert!(from_guides(&guides, None).is_err());
        guides.push(guide("WAS", "2026-12-13T07:00:00Z", Some(15)));
        assert!(from_guides(&guides, None).is_err());
        assert!(from_guides(&[], None).is_err());
        assert!(from_guides(&["{}".to_string()], None).is_err());
    }

    #[test]
    fn nothing_is_recorded_once_the_season_is_over() {
        assert!(matches!(
            from_guides(&site("2027-02-20T06:00:00Z", None), None),
            Ok(None)
        ));
    }

    #[test]
    fn the_stamp_commit_and_paths_are_read() {
        let bears = guide("CHI", "2026-12-13T06:00:00Z", Some(15));
        assert_eq!(
            published_at(&bears).as_deref(),
            Some("2026-12-13T06:00:00Z")
        );
        assert_eq!(published_at("<html>"), None);
        assert_eq!(
            commit(r#"{"project":"bear_down/cloudflare","commit":"abc","deployed_at":"x"}"#),
            Some("abc".to_string())
        );
        assert_eq!(commit(r#"{"commit":""}"#), None);
        assert_eq!(commit("not json"), None);
        assert_eq!(guide_path(Team::BEARS), "/rooting.json");
        let paths: std::collections::HashSet<String> = Team::all().map(guide_path).collect();
        assert_eq!(paths.len(), 32);
    }

    #[test]
    fn entries_round_trip_through_json_lines_and_a_bad_line_is_refused() {
        let entries = vec![entry("2026-12-13T06:00:00Z"), entry("2026-12-13T21:15:00Z")];
        let text: String = entries
            .iter()
            .filter_map(|entry| serde_json::to_string(entry).ok())
            .map(|line| line + "\n")
            .collect();
        assert_eq!(parse_lines(&text), Ok(entries));
        assert_eq!(parse_lines(""), Ok(Vec::new()));
        assert!(parse_lines("{broken\n").is_err());
    }

    #[test]
    fn guides_from_two_inputs_keys_are_two_builds() {
        let mut guides = site("2026-12-13T06:00:00Z", Some(15));
        if let Some(last) = guides.last_mut() {
            *last = last.replace("0123456789abcdef", "0000000000000000");
        }
        assert!(from_guides(&guides, None).is_err());
    }

    #[test]
    fn an_entry_kept_before_the_inputs_key_still_reads() {
        let mut old = serde_json::to_value(entry("2026-12-13T06:00:00Z")).unwrap_or_default();
        if let Some(fields) = old.as_object_mut() {
            for field in ["inputs", "simulator", "simulations"] {
                fields.remove(field);
            }
        }
        let entries = parse_lines(&old.to_string()).unwrap_or_default();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].inputs, None);
        assert_eq!(entries[0].simulator, None);
        assert_eq!(entries[0].simulations, None);
    }
}
