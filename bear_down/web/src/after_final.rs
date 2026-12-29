//! What stays proven right after a final: the odds API answers within
//! minutes, without the calculator, and the site's next build brings the
//! rest (`odds.rs`).

use crate::proven_picks::{Proven, ProvenSide};

/// What of this still holds for `games` once more results are in: what is
/// true in every finish is true in the ones left. A side on the yearly
/// win chances has to be proven again.
pub fn after_more_results(before: &Proven, games: &[&str]) -> Proven {
    let left = |id: &String| games.contains(&id.as_str());
    let kept = |ids: &[String]| ids.iter().filter(|id| left(id)).cloned().collect();
    let (sides, open): (Vec<ProvenSide>, Vec<ProvenSide>) = before
        .sides
        .iter()
        .filter(|side| left(&side.id))
        .cloned()
        .partition(ProvenSide::every_finish);
    let again = open.into_iter().map(|side| side.id);
    Proven {
        version: before.version.clone(),
        sides,
        cannot_matter: kept(&before.cannot_matter),
        not_proven: Vec::new(),
        out_of_time: again
            .chain(kept(&before.not_proven))
            .chain(kept(&before.out_of_time))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn after_a_final_only_what_holds_in_every_finish_is_kept() {
        let side = |id: &str, by: &str| ProvenSide {
            id: id.to_string(),
            root_for: "KC".to_string(),
            by: by.to_string(),
            swing: 1,
        };
        let before = Proven {
            version: "4.0".to_string(),
            sides: vec![
                side("a", "curve"),
                side("b", "every_finish"),
                side("over", "every_finish"),
            ],
            cannot_matter: vec!["c".to_string(), "over too".to_string()],
            not_proven: vec!["d".to_string()],
            out_of_time: vec!["e".to_string()],
        };
        let after = after_more_results(&before, &["a", "b", "c", "d", "e"]);
        assert_eq!(after.sides, vec![side("b", "every_finish")]);
        assert_eq!(after.cannot_matter, ["c"]);
        assert!(after.not_proven.is_empty());
        assert_eq!(after.out_of_time, ["a", "d", "e"]);
    }
}
