//! One conference's playoff bracket once its seeds are set: every way the
//! games left in it can go, and from those, which two teams can still meet,
//! in which round, and what has to happen first. Every way is gone through
//! (at most 64 a conference), so "can" and "can't" are both certain.
//!
//! The NFL's rule is one for every round: the best seed left plays the
//! worst, the next best the next worst, at the better seed's home. In the
//! wild card round the top seeds sit out.

/// How many rounds a conference plays: the wild card round, the divisional
/// round and the conference championship.
pub const ROUNDS: usize = 3;

/// One game as the seeds in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Win {
    pub round: usize,
    pub winner: usize,
    pub loser: usize,
}

/// A win a meeting needs. The loser is `None` when the winner may beat any
/// of several teams.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Need {
    pub round: usize,
    pub winner: usize,
    pub loser: Option<usize>,
}

/// A round two seeds can still meet in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meeting {
    pub round: usize,
    /// The wins still to come that every way to the game has.
    pub needs: Vec<Need>,
    /// Whether `needs` are all it takes.
    pub enough: bool,
}

/// A conference's bracket as it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bracket {
    seeds: usize,
    done: Vec<Win>,
    /// Every way the whole bracket can end, each as its games in order.
    ways: Vec<Vec<Win>>,
}

impl Bracket {
    /// The bracket of a conference with `seeds` playoff teams after the
    /// games in `done`. `None` for a field the NFL has never had, or when a
    /// game in `done` isn't one these seeds lead to: the seeds are wrong
    /// then, and nothing said from them could be trusted.
    pub fn new(seeds: usize, done: Vec<Win>) -> Option<Bracket> {
        let byes = match seeds {
            7 => 1,
            6 => 2,
            _ => return None,
        };
        let mut ways = Vec::new();
        play(
            byes,
            &done,
            &mut Vec::new(),
            (1..=seeds).collect(),
            &mut ways,
        );
        let fits = ways
            .first()
            .is_some_and(|way| done.iter().all(|win| way.contains(win)));
        fits.then_some(Bracket { seeds, done, ways })
    }

    /// The seeds that haven't lost, best first.
    pub fn alive(&self) -> Vec<usize> {
        (1..=self.seeds)
            .filter(|&seed| self.done.iter().all(|win| win.loser != seed))
            .collect()
    }

    /// The round of `seed`'s next game and everyone it can be against, best
    /// seed first. `None` once it has lost or won the conference.
    pub fn next(&self, seed: usize) -> Option<(usize, Vec<usize>)> {
        let open =
            |win: &&Win| (win.winner == seed || win.loser == seed) && !self.done.contains(win);
        let games: Vec<&Win> = self
            .ways
            .iter()
            .filter_map(|way| way.iter().find(open))
            .collect();
        let round = games.iter().map(|win| win.round).min()?;
        let mut rivals: Vec<usize> = games
            .iter()
            .filter(|win| win.round == round)
            .map(|win| win.winner + win.loser - seed)
            .collect();
        rivals.sort_unstable();
        rivals.dedup();
        Some((round, rivals))
    }

    /// Whether `seed` sits out the wild card round.
    pub fn has_bye(&self, seed: usize) -> bool {
        let plays = |win: &Win| win.round == 0 && (win.winner == seed || win.loser == seed);
        !self.ways.iter().flatten().any(plays)
    }

    /// Every round `a` and `b` can still meet in, first to last. Empty once
    /// one of them has lost.
    pub fn meetings(&self, a: usize, b: usize) -> Vec<Meeting> {
        let between =
            |win: &Win| (win.winner, win.loser) == (a, b) || (win.winner, win.loser) == (b, a);
        (0..ROUNDS)
            .filter_map(|round| {
                let meet = |way: &&Vec<Win>| {
                    way.iter()
                        .any(|win| win.round == round && between(win) && !self.done.contains(win))
                };
                let ways: Vec<&Vec<Win>> = self.ways.iter().filter(meet).collect();
                let (first, rest) = ways.split_first()?;
                let needs: Vec<Need> = first
                    .iter()
                    .filter(|win| win.round < round && !self.done.contains(win))
                    .filter_map(|win| shared(win, rest))
                    .collect();
                let enough = self
                    .ways
                    .iter()
                    .filter(|way| needs.iter().all(|need| holds(need, way)))
                    .all(|way| meet(&way));
                Some(Meeting {
                    round,
                    needs,
                    enough,
                })
            })
            .collect()
    }
}

/// `win` as something every way in `rest` has too, without its loser when
/// they differ on it.
fn shared(win: &Win, rest: &[&Vec<Win>]) -> Option<Need> {
    let need = |loser| Need {
        round: win.round,
        winner: win.winner,
        loser,
    };
    [need(Some(win.loser)), need(None)]
        .into_iter()
        .find(|need| rest.iter().all(|way| holds(need, way)))
}

/// Whether `way` has the win `need` asks for.
fn holds(need: &Need, way: &[Win]) -> bool {
    way.iter().any(|win| {
        win.round == need.round
            && win.winner == need.winner
            && need.loser.is_none_or(|loser| loser == win.loser)
    })
}

/// Plays on from `left`, the seeds still in, best first, and adds every way
/// the bracket can end to `ways`. A game in `done` keeps its result.
fn play(byes: usize, done: &[Win], way: &mut Vec<Win>, left: Vec<usize>, ways: &mut Vec<Vec<Win>>) {
    if left.len() == 1 {
        ways.push(way.clone());
        return;
    }
    let round = way.last().map_or(0, |win| win.round + 1);
    let (resting, playing) = left.split_at(if round == 0 { byes } else { 0 });
    let half = playing.len() / 2;
    for upsets in 0..1_u32 << half {
        let wins: Vec<Win> = (0..half)
            .map(|game| {
                let (better, worse) = (playing[game], playing[playing.len() - 1 - game]);
                let (winner, loser) = if upsets >> game & 1 == 1 {
                    (worse, better)
                } else {
                    (better, worse)
                };
                Win {
                    round,
                    winner,
                    loser,
                }
            })
            .collect();
        let upset = |win: &Win| {
            done.contains(&Win {
                round,
                winner: win.loser,
                loser: win.winner,
            })
        };
        if wins.iter().any(upset) {
            continue;
        }
        let mut on: Vec<usize> = resting.to_vec();
        on.extend(wins.iter().map(|win| win.winner));
        on.sort_unstable();
        let played = way.len();
        way.extend(wins);
        play(byes, done, way, on, ways);
        way.truncate(played);
    }
}

#[cfg(test)]
mod tests {
    use bear_down_clinch::meet;

    use super::*;

    fn win(round: usize, winner: usize, loser: usize) -> Win {
        Win {
            round,
            winner,
            loser,
        }
    }

    fn bracket(seeds: usize, done: &[Win]) -> Bracket {
        match Bracket::new(seeds, done.to_vec()) {
            Some(bracket) => bracket,
            None => panic!("{done:?} should fit {seeds} seeds"),
        }
    }

    #[test]
    fn before_any_game_it_agrees_with_the_regular_seasons_answers() {
        for seeds in [6, 7] {
            let fresh = bracket(seeds, &[]);
            assert_eq!(fresh.ways.len(), 1 << (seeds - 1));
            for a in 1..=seeds {
                for b in (1..=seeds).filter(|&b| b != a) {
                    let ours: Vec<usize> = fresh.meetings(a, b).iter().map(|m| m.round).collect();
                    let theirs: Vec<usize> = meet::meetings(seeds, a, b)
                        .iter()
                        .map(|m| m.round as usize)
                        .collect();
                    assert_eq!(ours, theirs, "{seeds} seeds, {a} and {b}");
                }
            }
        }
    }

    #[test]
    fn a_meeting_says_which_wins_it_needs_and_whether_they_are_enough() {
        let fresh = bracket(7, &[]);
        // The wild card games are set by the seeds.
        assert_eq!(
            fresh.meetings(2, 7),
            [Meeting {
                round: 0,
                needs: Vec::new(),
                enough: true
            }]
        );
        let need = |round, winner, loser| Need {
            round,
            winner,
            loser,
        };
        // The fifth seed is the worst one left only when no sixth or
        // seventh gets through.
        let found = fresh.meetings(1, 5);
        assert_eq!(
            found[0].needs,
            [
                need(0, 2, Some(7)),
                need(0, 3, Some(6)),
                need(0, 5, Some(4))
            ]
        );
        assert!(found[0].enough);
        // In the championship, both win twice, over whoever it is.
        assert_eq!(found[1].round, 2);
        assert_eq!(
            found[1].needs,
            [need(0, 5, Some(4)), need(1, 1, None), need(1, 5, None)]
        );
        assert!(found[1].enough);
    }

    #[test]
    fn results_so_far_narrow_it_down() {
        // 2024's AFC after the wild card round: the 2, 3 and 4 seeds won.
        let wild_card = [win(0, 2, 7), win(0, 3, 6), win(0, 4, 5)];
        let now = bracket(7, &wild_card);
        assert_eq!(now.alive(), [1, 2, 3, 4]);
        assert_eq!(now.next(1), Some((1, vec![4])));
        assert_eq!(now.next(7), None);
        assert!(now.has_bye(1) && !now.has_bye(2));
        assert_eq!(now.meetings(1, 7), []);
        assert_eq!(now.meetings(2, 3)[0].needs, []);
        assert!(now.meetings(2, 3)[0].enough);
        assert_eq!(now.meetings(1, 2).len(), 1);
        // One game in: who the top seed gets is still open.
        let one = bracket(7, &[win(0, 2, 7)]);
        assert_eq!(one.next(1), Some((1, vec![4, 5, 6])));
        // And once it is over, the winner has no game left here.
        let mut all = wild_card.to_vec();
        all.extend([win(1, 1, 4), win(1, 2, 3), win(2, 1, 2)]);
        let over = bracket(7, &all);
        assert_eq!(over.alive(), [1]);
        assert_eq!(over.next(1), None);
    }

    #[test]
    fn a_game_the_seeds_do_not_lead_to_is_refused() {
        assert_eq!(Bracket::new(7, vec![win(0, 1, 7)]), None);
        assert_eq!(Bracket::new(7, vec![win(0, 2, 7), win(1, 2, 7)]), None);
        assert_eq!(Bracket::new(5, Vec::new()), None);
    }
}
