//! Random finishes against every promise, for the weeks that have too many
//! finishes to list.

use bear_down_clinch::Field;

use crate::every::{Report, difference};
use crate::finish::Dice;
use crate::places::{TOSSES, places};
use crate::promise::Published;

/// Holds `published` against `draws` finishes drawn at random.
pub fn check(name: &str, field: &Field, published: &Published, draws: u64, seed: u64) -> Report {
    let mut dice = Dice::new(seed);
    let mut report = Report {
        name: name.to_string(),
        promises: published.promises.len(),
        ..Report::default()
    };
    for _ in 0..draws {
        let finish = dice.finish(field);
        let places = places(&finish.standings, field.wild_cards, TOSSES);
        report.finishes += 1;
        for promise in &published.promises {
            if promise.broken(field, &finish, &places) {
                report.breaks += 1;
                if report.broken.len() < 20 {
                    let difference = difference(field, promise, &finish, &places);
                    report.broken.push(difference);
                }
            }
        }
    }
    // A draw that breaks nothing says nothing about tightness.
    report.unknown = published.too_strong.len();
    report
}
