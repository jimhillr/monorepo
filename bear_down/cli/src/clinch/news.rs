//! What a win settled, for the header after it (BEAR-023, decision 0024
//! point 5): the goal it clinched and how many wins away the
//! next one is, from the results alone.

use bear_down_core::{Season, Team};

use super::entry::title;
use crate::why::nickname;
use bear_down_clinch::ways::enough_alone;
use bear_down_clinch::{Field, Goal, State, needs};

/// What is certain now that wasn't before the week of the win.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct News {
    /// "NFC North champions.", when the week clinched a goal: only the
    /// biggest, since each brings the ones under it.
    pub clinched: Option<String>,
    /// "2 wins away from the NFC North.", or "Beat the Lions to clinch the
    /// NFC North." when one win is enough.
    pub away: Option<String>,
    /// Whether the division is clinched, this week or before.
    pub division: bool,
}

/// What `team` settled between `before` and `now`. Nothing for a season
/// whose games can't be ranked by wins.
pub fn news(now: &Season<'_>, before: &Season<'_>, team: Team) -> News {
    let (Ok(now), Ok(before)) = (Field::new(now), Field::new(before)) else {
        return News::default();
    };
    let [playoffs, division, top_seed] =
        [Goal::Playoffs, Goal::Division, Goal::TOP_SEED].map(|goal| needs(&now, team, goal));
    let clinched = [&top_seed, &division, &playoffs]
        .into_iter()
        .find(|goal| goal.state == State::Clinched)
        .filter(|goal| needs(&before, team, goal.goal).state != State::Clinched)
        .map(|goal| clinched_line(team, goal.goal));
    let away = [&division, &top_seed, &playoffs]
        .into_iter()
        .find_map(|goal| Some((goal.goal, goal.wins?)))
        .filter(|&(goal, wins)| {
            // Only when the week brought it closer.
            needs(&before, team, goal).wins.is_none_or(|was| was > wins)
        })
        .map(|(goal, wins)| {
            // Two wins do it, but one of them may be enough alone.
            let alone = if wins > 1 {
                enough_alone(&now, team, goal)
            } else {
                Vec::new()
            };
            match alone.first() {
                Some(&rival) => beat_line(team, goal, rival),
                None => away_line(team, goal, wins),
            }
        });
    News {
        clinched,
        away,
        division: division.state == State::Clinched,
    }
}

/// How many of its own wins clinch `goal`, whatever anyone else does. A goal
/// that needs help as well has no line: it is not much to celebrate.
fn away_line(team: Team, goal: Goal, wins: u32) -> String {
    let goal = title(team, goal);
    let wins = match wins {
        1 => "1 win".to_string(),
        wins => format!("{wins} wins"),
    };
    format!("{wins} away from the {goal}.")
}

/// "Beat the Lions to clinch the NFC North.", where that win is enough.
fn beat_line(team: Team, goal: Goal, rival: Team) -> String {
    format!(
        "Beat the {} to clinch the {}.",
        nickname(rival),
        title(team, goal)
    )
}

fn clinched_line(team: Team, goal: Goal) -> String {
    match goal {
        Goal::Playoffs => "In the playoffs.".to_string(),
        Goal::Division => format!("{} champions.", team.division()),
        goal => format!("{} clinched.", title(team, goal)),
    }
}
