//! The records behind a tiebreaker (Jim, 2026-12-27: "include the records
//! and teams"): "5-1 to 4-2 against teams both played (Vikings, Eagles,
//! Falcons, Seahawks and Dolphins)".

use bear_down_core::{Record, Step, Team};

use crate::why::{list, nickname};
use bear_down_clinch::Field;
use bear_down_clinch::strength_range::after;
use bear_down_clinch::week::Result;

/// The two teams' records at `step` in the worst finish with `results` in:
/// `team` loses its other games and `rival` wins its. `None` when that
/// doesn't leave them level, or the step has no record to show.
pub(super) fn records(
    field: &Field,
    (team, rival): (Team, Team),
    step: Step,
    results: &[Result],
) -> Option<String> {
    let mut end = after(field, results)?;
    let open = |season: &Field| {
        let mut games = season.left.iter();
        games.position(|game| game.has(team) || game.has(rival))
    };
    while let Some(index) = open(&end) {
        let game = &end.left[index];
        let winner = if game.has(rival) {
            rival
        } else {
            game.opponent(team)
        };
        end = end.with_win(index, winner)?;
    }
    if end.points[team.index()] != end.points[rival.index()] {
        return None;
    }
    let standings = &end.standings;
    let (ours, theirs, games): (Record, Record, String) = match step {
        Step::HeadToHead => (
            standings.record_against(team, rival),
            standings.record_against(rival, team),
            "against each other".to_string(),
        ),
        Step::DivisionRecord => (
            standings.division_record(team),
            standings.division_record(rival),
            "in the division".to_string(),
        ),
        Step::ConferenceRecord => (
            standings.conference_record(team),
            standings.conference_record(rival),
            "in the conference".to_string(),
        ),
        Step::CommonGames => {
            let met = |who: Team, other: Team| standings.record_against(who, other).games() > 0;
            let both: Vec<Team> = Team::all()
                .filter(|&other| other != team && other != rival)
                .filter(|&other| met(team, other) && met(rival, other))
                .collect();
            let of = |who: Team| both.iter().map(|&o| standings.record_against(who, o)).sum();
            let names: Vec<String> = both.iter().map(|&o| nickname(o).to_string()).collect();
            let games = format!("against teams both played ({})", list(&names));
            (of(team), of(rival), games)
        }
        Step::StrengthOfVictory | Step::StrengthOfSchedule => return None,
    };
    Some(format!("{ours} to {theirs} {games}"))
}
