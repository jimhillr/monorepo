//! Why a core function couldn't do its job, as values callers can match on
//! (QUAL-207) instead of strings they can only print.

/// What went wrong in the core's public API. [`crate::games::ParseError`]
/// covers reading `games.csv`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// The schedule has no games for this season.
    #[error("no {year} season in the schedule")]
    NoSeason { year: u16 },
    /// The season has no such week.
    #[error("the {year} season has no week {week}")]
    NoWeek { year: u16, week: u8 },
    /// The season is before today's divisions, which standings need.
    #[error("{year} is before {first}, when today's divisions began")]
    SeasonTooEarly { year: u16, first: u16 },
    /// A game names a team that isn't one of the 32.
    #[error("{game} has unknown team {team:?}")]
    UnknownTeam { game: String, team: String },
    /// A game left this week was not measured by the relevance pass.
    #[error("{game} is missing from the relevance pass")]
    MissingRelevance { game: String },
    /// A simulation was asked to measure no teams.
    #[error("no teams to measure")]
    NoTeams,
    /// The season.s Super Bowl hasn.t been played, so a backtest can.t score
    /// it.
    #[error("the {year} season has no played Super Bowl")]
    UnfinishedSeason { year: u16 },
}

impl Error {
    /// An [`Error::UnknownTeam`] for `team` in `game`.
    pub(crate) fn unknown_team(game: &str, team: &str) -> Self {
        Error::UnknownTeam {
            game: game.to_string(),
            team: team.to_string(),
        }
    }
}
