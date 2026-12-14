//! The leader boards in passing, rushing, receiving and defense.

use serde::Serialize;

use super::PlayerSeason;

/// A leader board: what it ranks by and how it reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Passing,
    Rushing,
    Receiving,
    Tackles,
    Sacks,
    Interceptions,
}

impl Category {
    pub const ALL: [Category; 6] = [
        Category::Passing,
        Category::Rushing,
        Category::Receiving,
        Category::Tackles,
        Category::Sacks,
        Category::Interceptions,
    ];

    /// "Passing".
    pub fn name(self) -> &'static str {
        match self {
            Category::Passing => "Passing",
            Category::Rushing => "Rushing",
            Category::Receiving => "Receiving",
            Category::Tackles => "Tackles",
            Category::Sacks => "Sacks",
            Category::Interceptions => "Interceptions",
        }
    }

    /// What the board is sorted by.
    pub fn key(self, player: &PlayerSeason) -> f64 {
        match self {
            Category::Passing => player.passing_yards,
            Category::Rushing => player.rushing_yards,
            Category::Receiving => player.receiving_yards,
            Category::Tackles => player.tackles,
            Category::Sacks => player.sacks,
            Category::Interceptions => player.interceptions,
        }
    }
}

/// The top `count` players in `category`, of `team` or of the league
/// when `team` is `None`, best first; ties by name, and nobody at zero.
pub fn leaders<'p>(
    players: &'p [PlayerSeason],
    category: Category,
    team: Option<&str>,
    count: usize,
) -> Vec<&'p PlayerSeason> {
    let mut board: Vec<&PlayerSeason> = players
        .iter()
        .filter(|player| team.is_none_or(|team| player.team == team))
        .filter(|player| category.key(player) > 0.0)
        .collect();
    board.sort_by(|a, b| {
        category
            .key(b)
            .total_cmp(&category.key(a))
            .then_with(|| a.name.cmp(&b.name))
    });
    board.truncate(count);
    board
}
