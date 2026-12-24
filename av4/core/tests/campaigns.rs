//! Moving between campaigns.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::campaign::{Campaign, window_title};
use av4_core::db;
use common::{campaign, new_database};

#[test]
fn avf_010_next_campaign_stops_at_thirty() {
    assert_eq!(campaign(5).next(), Some(campaign(6)));
    assert_eq!(campaign(29).next(), Some(campaign(30)));
    assert_eq!(campaign(30).next(), None);

    let db = new_database();
    db.execute("UPDATE options SET current_campaign_number = 29", [])
        .unwrap();
    assert!(db::step_campaign(&db, true).unwrap());
    assert_eq!(db::current_campaign(&db).unwrap(), campaign(30));
    assert!(!db::step_campaign(&db, true).unwrap(), "nothing past 30");
    assert_eq!(db::current_campaign(&db).unwrap(), campaign(30));
}

#[test]
fn avf_011_previous_campaign_stops_at_one() {
    assert_eq!(campaign(2).previous(), Some(campaign(1)));
    assert_eq!(campaign(1).previous(), None);

    let db = new_database();
    assert_eq!(
        db::current_campaign(&db).unwrap(),
        campaign(1),
        "a new database is in campaign 1"
    );
    assert!(!db::step_campaign(&db, false).unwrap(), "nothing before 1");
    assert_eq!(db::current_campaign(&db).unwrap(), campaign(1));
    assert!(db::step_campaign(&db, true).unwrap());
    assert!(db::step_campaign(&db, false).unwrap());
    assert_eq!(db::current_campaign(&db).unwrap(), campaign(1));
}

#[test]
fn avf_011_stepping_never_changes_the_year() {
    let mut at = Campaign {
        year: 2007,
        number: 1,
    };
    while let Some(next) = at.next() {
        at = next;
    }
    assert_eq!(
        at,
        Campaign {
            year: 2007,
            number: 30
        }
    );
}

#[test]
fn avf_012_the_title_bar_names_the_campaign_year_and_version() {
    assert_eq!(
        window_title(campaign(5), "5.8.30", true),
        "AV4  (Campaign 5 For 2007) - Version 5.8.30 Registered"
    );
    assert_eq!(
        window_title(campaign(5), "5.8.30", false),
        "AV4  (Campaign 5 For 2007) - Version 5.8.30 Evaluation"
    );
}
