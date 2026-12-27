//! The marks and magic numbers on the standings page (BEAR-019), which
//! count tiebreakers where the results already settle them.

use bear_down_core::{Season, Team};

use super::field::{Field, Goal};
use super::numbers::{Needs, State, needs};
use crate::why::nickname;

/// The goals the standings page has a mark or a number for.
const MARKED: [Goal; 3] = [Goal::Playoffs, Goal::Division, Goal::TOP_SEED];

/// What is certain for every team of one season.
pub struct Marks {
    /// Indexed by [`Team::index`], in [`MARKED`]'s order.
    needs: Vec<[Needs; 3]>,
}

impl Marks {
    /// `season`'s marks, or `None` when it is over or its games can't be
    /// ranked by wins: the record-only marks stand then.
    pub fn new(season: &Season<'_>) -> Option<Marks> {
        let field = Field::new(season).ok()?;
        field.week?;
        let mut teams: Vec<Team> = Team::all().collect();
        teams.sort_by_key(|team| team.index());
        Some(Marks {
            needs: teams
                .into_iter()
                .map(|team| MARKED.map(|goal| needs(&field, team, goal)))
                .collect(),
        })
    }

    fn of(&self, team: Team, goal: Goal) -> Option<&Needs> {
        self.needs
            .get(team.index())?
            .iter()
            .find(|needs| needs.goal == goal)
    }

    fn is(&self, team: Team, goal: Goal, state: State) -> bool {
        self.of(team, goal)
            .is_some_and(|needs| needs.state == state)
    }

    /// The team's mark, as fans say it.
    pub fn name(&self, team: Team) -> &'static str {
        if self.is(team, Goal::TOP_SEED, State::Clinched) {
            "Clinched No. 1 seed"
        } else if self.is(team, Goal::Division, State::Clinched) {
            "Clinched division"
        } else if self.is(team, Goal::Playoffs, State::Clinched) {
            "Clinched playoff spot"
        } else if self.is(team, Goal::Playoffs, State::Out) {
            "Eliminated"
        } else {
            "In the hunt"
        }
    }

    /// One sentence for each of `team`'s goals that has a magic number:
    /// "Bears: 3 vs. Lions and 2 vs. Vikings, or 2 Bears wins."
    fn line(&self, team: Team, goal: Goal) -> Option<String> {
        let needs = self.of(team, goal)?;
        if needs.state != State::Open || needs.rivals.is_empty() {
            return None;
        }
        let numbers: Vec<String> = needs
            .rivals
            .iter()
            .map(|&(rival, number)| format!("{number} vs. {}", nickname(rival)))
            .collect();
        // Beating a rival takes 2 or 3 off its number, so fewer wins than that
        // can clinch on their own. Said only then.
        let biggest = needs.rivals.iter().map(|&(_, number)| number).max();
        let nick = nickname(team);
        let own = match needs.wins.filter(|&wins| Some(wins) < biggest) {
            Some(1) => format!(", or 1 {nick} win"),
            Some(wins) => format!(", or {wins} {nick} wins"),
            None => String::new(),
        };
        Some(format!("{nick}: {}{own}.", crate::why::list(&numbers)))
    }

    /// The division leader's magic number line, when the race is close
    /// enough to have one.
    pub fn division_line(&self, leader: Team) -> Option<String> {
        self.line(leader, Goal::Division)
    }

    /// The No. 1 seed's, for the team that has it now.
    pub fn top_seed_line(&self, leader: Team) -> Option<String> {
        self.line(leader, Goal::TOP_SEED)
    }

    /// The playoff magic numbers of the teams in `order` that hold a spot
    /// now and haven't clinched it, "Lions 2, Rams 1".
    pub fn playoff_line(&self, order: &[Team]) -> Option<String> {
        let numbers: Vec<String> = order
            .iter()
            .filter_map(|&team| {
                let needs = self.of(team, Goal::Playoffs)?;
                let number = needs.rivals.first().map(|&(_, n)| n).or(needs.wins)?;
                (needs.state == State::Open).then(|| format!("{} {number}", nickname(team)))
            })
            .collect();
        (!numbers.is_empty()).then(|| format!("{}.", crate::why::list(&numbers)))
    }
}
