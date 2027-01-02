use super::*;
use crate::format::FinalCheck;

const KICKOFF: &str = "2026-12-25T18:00:00Z";

fn at(text: &str) -> u64 {
    time::parse(text).unwrap_or_else(|| panic!("{text} should be a time"))
}

fn game(state: GameState, kickoff: &str) -> Game {
    Game {
        id: "2026_16_GB_CHI".into(),
        state,
        kickoff: kickoff.into(),
        away: "GB".into(),
        home: "CHI".into(),
        away_score: 17,
        home_score: 24,
        period: 0,
        clock: String::new(),
        possession: String::new(),
        changed_at: kickoff.into(),
        final_check: FinalCheck::Unchecked,
    }
}

fn file(state: GameState, fetched_at: &str) -> Scoreboard {
    Scoreboard {
        fetched_at: fetched_at.into(),
        games: vec![game(state, KICKOFF)],
        ..Scoreboard::empty(FeedState::Live, "BALLDONTLIE")
    }
}

fn keys(state: GameState, fetched_at: &str, now: &str) -> Vec<String> {
    board(Some(&file(state, fetched_at)), true, at(now))
        .problems
        .into_iter()
        .map(|p| p.key)
        .collect()
}

#[test]
fn a_healthy_game_day_has_no_problems() {
    use GameState::{Final, InProgress, Scheduled};
    let none: [&str; 0] = [];
    // Asleep since the morning, then the first poll of the day is due.
    let morning = "2026-12-25T11:50:00Z";
    assert_eq!(keys(Scheduled, morning, "2026-12-25T17:49:00Z"), none);
    assert_eq!(keys(Scheduled, morning, "2026-12-25T17:52:00Z"), none);
    let during = "2026-12-25T19:30:00Z";
    assert_eq!(keys(InProgress, during, "2026-12-25T19:30:20Z"), none);
    let over = "2026-12-25T21:10:00Z";
    assert_eq!(keys(Final, over, "2026-12-26T03:00:00Z"), none);
}

#[test]
fn a_problem_says_what_to_do() {
    let said = board(None, false, at(KICKOFF)).problems;
    assert_eq!(said[0].fix, CHECK_SOURCE);
}

#[test]
fn a_feed_that_fails_during_a_game_is_a_problem() {
    let read = "2026-12-25T19:30:00Z";
    assert_eq!(
        keys(GameState::InProgress, read, "2026-12-25T19:35:01Z"),
        ["scores-late"]
    );
    // It never woke for the game.
    let morning = "2026-12-25T11:50:00Z";
    assert_eq!(
        keys(GameState::Scheduled, morning, "2026-12-25T17:55:00Z"),
        ["scores-late"]
    );
    let said = board(
        Some(&file(GameState::InProgress, read)),
        true,
        at("2026-12-25T19:42:00Z"),
    );
    assert!(
        said.problems[0].what.contains("12 minutes"),
        "{:?}",
        said.problems
    );
}

#[test]
fn a_feed_that_sleeps_through_two_looks_is_a_problem_before_the_game() {
    let read = "2026-12-24T22:00:00Z";
    assert_eq!(
        keys(GameState::Scheduled, read, "2026-12-25T11:00:01Z"),
        ["scores-asleep"]
    );
}

#[test]
fn a_stuck_source_is_a_problem() {
    let now = "2026-12-25T18:46:00Z";
    assert_eq!(keys(GameState::Scheduled, now, now), ["game-not-started"]);
    let now = "2026-12-25T23:01:00Z";
    assert_eq!(keys(GameState::InProgress, now, now), ["game-not-over"]);
}

#[test]
fn no_source_and_no_file_are_problems() {
    let now = at(KICKOFF);
    let good = file(GameState::Scheduled, KICKOFF);
    let none = Scoreboard::empty(FeedState::NoSource, "none");
    for (stored, source) in [(None, true), (Some(&good), false), (Some(&none), true)] {
        let said = board(stored, source, now);
        assert_eq!(said.problems[0].key, "no-scores");
    }
}

#[test]
fn a_final_must_reach_the_odds() {
    let before = Some("2026-12-25T05:50:00Z");
    // Fresh final: the Oddsmaker is still trying.
    assert_eq!(odds(Some(20 * 60), before, None), None);
    let late = odds(Some(ODDS_LATE + 60), before, None);
    assert_eq!(late.map(|p| p.key), Some("final-not-in-odds".into()));

    // Given up on, or never handed over: nothing is pending, but the odds
    // are from before the game ended.
    let stored = file(GameState::Final, "2026-12-25T23:00:00Z");
    let soon = board(Some(&stored), true, at("2026-12-25T22:59:00Z"));
    assert_eq!(soon.odds_after, None);
    let due = board(Some(&stored), true, at("2026-12-25T23:01:00Z")).odds_after;
    assert_eq!(due, Some(at("2026-12-25T20:00:00Z")));
    let missed = odds(None, before, due);
    assert_eq!(missed.map(|p| p.key), Some("final-not-in-odds".into()));
    assert_eq!(odds(None, Some("2026-12-25T21:20:00Z"), due), None);

    let unread = odds(None, None, None);
    assert_eq!(unread.map(|p| p.key), Some("odds-unread".into()));
}

fn tally(updated_at: &str, next_look: &str) -> Tally {
    Tally {
        built_at: Some(updated_at.into()),
        updated_at: Some(updated_at.into()),
        next_look: Some(next_look.into()),
        ..Tally::default()
    }
}

#[test]
fn a_missed_injury_morning_is_a_problem_only_near_a_game() {
    let key =
        |tally: Option<&Tally>, near, now: &str| injuries(tally, near, at(now)).map(|p| p.key);
    let kept = tally("2026-12-24T07:01:00Z", "2026-12-25T13:15:00Z");
    // Friday's looks are still going, then they have all found nothing.
    assert_eq!(key(Some(&kept), true, "2026-12-25T12:30:00Z"), None);
    let late = key(Some(&kept), true, "2026-12-25T13:02:00Z");
    assert_eq!(late.as_deref(), Some("injuries-late"));
    assert_eq!(key(Some(&kept), false, "2026-12-25T13:02:00Z"), None);
    let asleep = key(Some(&kept), false, "2026-12-25T14:16:00Z");
    assert_eq!(asleep.as_deref(), Some("injuries-asleep"));
    let unread = key(None, true, "2026-12-25T13:02:00Z");
    assert_eq!(unread.as_deref(), Some("injuries-unread"));
}

#[test]
fn a_problem_never_names_a_game_a_team_or_a_score() {
    let stored = file(GameState::InProgress, "2026-12-25T18:00:00Z");
    let said = board(Some(&stored), true, at("2026-12-25T23:30:00Z"));
    assert_eq!(said.problems.len(), 2);
    let text = serde_json::to_string(&said).unwrap();
    for word in ["GB", "CHI", "2026_16", "score\":", "17", "24"] {
        assert!(!text.contains(word), "{word} in {text}");
    }
}

#[test]
fn says_when_the_standings_miss_a_final() {
    let after = Some(at("2026-12-27T20:00:00Z"));
    let tally = |built_at: Option<&str>, failed_in_a_row| crate::standings::Tally {
        built_at: built_at.map(Into::into),
        finals: 240,
        failed_in_a_row,
    };
    let key = |tally, after| standings(&tally, after).map(|p| p.key);
    let late = Some("standings-late".to_string());
    assert_eq!(key(tally(Some("2026-12-27T21:20:00Z"), 1), after), None);
    assert_eq!(key(tally(Some("2026-12-27T07:15:00Z"), 0), after), late);
    assert_eq!(key(tally(Some("2026-12-27T07:15:00Z"), 0), None), None);
    // Nothing kept yet is fine, but not two failures in a row.
    assert_eq!(key(tally(None, 0), after), None);
    assert_eq!(key(tally(None, 2), after), late);
}

#[test]
fn says_when_the_stats_or_matchups_stopped_following() {
    let morning = "2026-12-27T07:15:00Z";
    let after = Some(at("2026-12-27T20:00:00Z"));
    let key = |section, failed_in_a_row, due| {
        let tally = pages::Tally {
            built_at: Some(morning.into()),
            failed_in_a_row,
        };
        super::pages(section, &tally, due).map(|p| p.key)
    };
    let late = Some("matchups-late".to_string());
    assert_eq!(key(Section::Matchups, 0, after), late);
    assert_eq!(key(Section::Matchups, 0, None), None);
    assert_eq!(key(Section::Stats, 1, None), None);
    assert_eq!(key(Section::Stats, 2, None), Some("stats-late".to_string()));
    let none = pages::Tally::default();
    assert_eq!(super::pages(Section::Matchups, &none, after), None);
}

#[test]
fn an_owner_with_no_email_is_a_problem_that_never_quotes_the_secret() {
    for unset in ["", "  ", "not-an-email", "@", "someone@", "@example.com"] {
        let problem = owner(unset).expect(unset);
        assert_eq!(problem.key, "owner-not-set");
        let said = serde_json::to_string(&problem).unwrap();
        assert!(!said.contains("someone") && !said.contains("not-an-email"));
    }
    assert_eq!(owner("someone@example.com"), None);
    assert_eq!(owner(" someone@example.com\n"), None);
}

#[test]
fn the_public_hears_live_or_degraded_and_never_why() {
    let well = public_info(&[], Some("abc"));
    assert_eq!(well["status"], LIVE);
    assert_eq!(well["odds_inputs"], "abc");
    let problems = [
        owner("").expect("no owner is a problem"),
        Problem::new("no-scores", "The key is missing.", CHECK_SOURCE),
    ];
    let said = public_info(&problems, None);
    assert_eq!(said["status"], DEGRADED);
    let keys: Vec<&String> = said.as_object().expect("an object").keys().collect();
    assert_eq!(keys, ["format", "odds_inputs", "project", "status"]);
    let text = said.to_string();
    for problem in &problems {
        for words in [&problem.key, &problem.what, &problem.fix] {
            assert!(!text.contains(words.as_str()), "{text}");
        }
    }
}
