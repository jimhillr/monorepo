use super::*;
use crate::up_next::tests::{day, show, watched_episodes};
use crate::{Episode, EpisodeId};

/// Two seasons of two, a special in season 1, one in no season, and season
/// 2's last episode still to come on 2026-02-01.
fn running_show() -> Show {
    let mut show = show(1, "Running", &[2, 2]);
    show.episodes[3].released = Some(day("2026-02-01"));
    for (id, season) in [(90, 1), (91, 0)] {
        show.episodes.push(Episode {
            id: EpisodeId(id),
            season,
            number: (season == 0).then_some(1),
            name: "Special".into(),
            released: Some(day("2020-01-01")),
        });
    }
    show
}

fn ids(show: &Show, places: &[usize]) -> Vec<EpisodeId> {
    places.iter().map(|at| show.episodes[*at].id).collect()
}

#[test]
fn cued_003_a_season_or_show_marks_only_its_released_episodes() {
    let show = running_show();
    let nothing = Watched::default();
    let today = day("2026-01-01");
    assert_eq!(
        to_mark(&show, Some(1), &nothing, today),
        ids(&show, &[0, 1])
    );
    assert_eq!(to_mark(&show, Some(2), &nothing, today), ids(&show, &[2]));
    assert_eq!(
        to_mark(&show, None, &nothing, today),
        ids(&show, &[0, 1, 2])
    );
    assert_eq!(to_mark(&show, Some(3), &nothing, today), []);
}

#[test]
fn cued_003_marking_a_season_leaves_what_is_already_watched() {
    let show = running_show();
    let watched = watched_episodes(&show, &[0]);
    assert_eq!(
        to_mark(&show, Some(1), &watched, day("2026-01-01")),
        ids(&show, &[1])
    );
}

#[test]
fn cued_003_a_season_counts_as_watched_when_all_its_episodes_are() {
    let show = running_show();
    assert!(!season_watched(&show, 1, &watched_episodes(&show, &[0])));
    assert!(season_watched(&show, 1, &watched_episodes(&show, &[0, 1])));
    // One episode of season 2 is still to come.
    assert!(!season_watched(&show, 2, &watched_episodes(&show, &[2])));
    assert!(!season_watched(&show, 9, &Watched::default()));
}

#[test]
fn cued_001_a_show_leaves_the_list_once_every_released_episode_is_watched() {
    let show = running_show();
    let watched = watched_episodes(&show, &[0, 1, 2]);
    assert!(!caught_up(
        &show,
        &watched_episodes(&show, &[0, 1]),
        day("2026-01-01")
    ));
    assert!(caught_up(&show, &watched, day("2026-01-01")));
    assert!(
        !caught_up(&show, &watched, day("2026-02-01")),
        "a new episode is out"
    );
}

#[test]
fn cued_001_a_show_with_nothing_out_yet_stays_on_the_list() {
    let show = show(1, "Coming", &[2]);
    assert!(!caught_up(&show, &Watched::default(), day("1999-01-01")));
}
