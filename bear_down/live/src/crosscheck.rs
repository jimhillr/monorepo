//! The cross-check of finals against the second source (decision 0015,
//! point 6, and the plan's "Final means final"). A final the second source
//! hasn't confirmed is `unchecked`; one it disagrees with is `disputed`, and
//! the page says "Final, being checked" and the simulation waits.

use crate::format::{FinalCheck, Game, GameState};

/// What the second source says about one of the first source's games.
#[must_use]
pub fn check(game: &Game, second: Option<&Game>) -> FinalCheck {
    if game.state != GameState::Final {
        return FinalCheck::Unchecked;
    }
    match second {
        Some(other) if other.state == GameState::Final => {
            if (other.away_score, other.home_score) == (game.away_score, game.home_score) {
                FinalCheck::Confirmed
            } else {
                FinalCheck::Disputed
            }
        }
        // The second source still shows the game on: a final it can't back
        // yet. Unchecked, so the next check asks again.
        _ => FinalCheck::Unchecked,
    }
}

/// Marks each final in `games` with what `second` says, by nflverse id.
pub fn apply(games: &mut [Game], second: &[Game]) {
    for game in games.iter_mut() {
        let other = second.iter().find(|o| o.id == game.id);
        game.final_check = check(game, other);
    }
}

/// Keeps what an earlier check found for a final whose score hasn't
/// changed since, so the second source is asked only about new finals.
pub fn carry_over(games: &mut [Game], previous: &[Game]) {
    for game in games.iter_mut().filter(|g| g.state == GameState::Final) {
        if let Some(old) = previous.iter().find(|o| o.id == game.id)
            && old.state == GameState::Final
            && (old.away_score, old.home_score) == (game.away_score, game.home_score)
        {
            game.final_check = old.final_check;
        }
    }
}

/// Some final still waits for the second source.
#[must_use]
pub fn wanted(games: &[Game]) -> bool {
    games
        .iter()
        .any(|g| g.state == GameState::Final && g.final_check != FinalCheck::Confirmed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(state: GameState, away: u16, home: u16) -> Game {
        Game {
            id: "2026_15_CHI_GB".into(),
            state,
            kickoff: "2026-12-13T18:00:00Z".into(),
            away: "CHI".into(),
            home: "GB".into(),
            away_score: away,
            home_score: home,
            period: 4,
            clock: String::new(),
            possession: String::new(),
            changed_at: "2026-12-13T21:08:44Z".into(),
            final_check: FinalCheck::Unchecked,
        }
    }

    #[test]
    fn same_final_is_confirmed_and_a_different_one_disputed() {
        let shown = game(GameState::Final, 24, 20);
        let same = game(GameState::Final, 24, 20);
        let other = game(GameState::Final, 24, 23);
        assert_eq!(check(&shown, Some(&same)), FinalCheck::Confirmed);
        assert_eq!(check(&shown, Some(&other)), FinalCheck::Disputed);
    }

    #[test]
    fn a_final_the_second_source_lacks_stays_unchecked() {
        let shown = game(GameState::Final, 24, 20);
        assert_eq!(check(&shown, None), FinalCheck::Unchecked);
        let on = game(GameState::InProgress, 24, 20);
        assert_eq!(check(&shown, Some(&on)), FinalCheck::Unchecked);
    }

    #[test]
    fn games_in_progress_are_never_checked() {
        let shown = game(GameState::InProgress, 24, 20);
        let same = game(GameState::Final, 24, 20);
        assert_eq!(check(&shown, Some(&same)), FinalCheck::Unchecked);
    }

    #[test]
    fn a_confirmed_final_is_kept_until_its_score_changes() {
        let mut old = game(GameState::Final, 24, 20);
        old.final_check = FinalCheck::Confirmed;
        let mut now = [game(GameState::Final, 24, 20)];
        carry_over(&mut now, std::slice::from_ref(&old));
        assert_eq!(now[0].final_check, FinalCheck::Confirmed);
        assert!(!wanted(&now));

        let mut corrected = [game(GameState::Final, 24, 23)];
        carry_over(&mut corrected, &[old]);
        assert_eq!(corrected[0].final_check, FinalCheck::Unchecked);
        assert!(wanted(&corrected));
    }

    #[test]
    fn apply_matches_by_id() {
        let mut games = [game(GameState::Final, 24, 20)];
        let mut elsewhere = game(GameState::Final, 1, 2);
        elsewhere.id = "2026_15_DET_MIN".into();
        apply(&mut games, &[elsewhere, game(GameState::Final, 24, 20)]);
        assert_eq!(games[0].final_check, FinalCheck::Confirmed);
    }
}
