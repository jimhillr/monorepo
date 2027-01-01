//! What a person can always do with their own data, what they agree to
//! first, and how much one of them may do in a day.

use auth_sdk_account::wire::Standing as AccountStanding;
use cued_wire::{Agreement, Sharing};
use product_db::Insert;
use sha2::{Digest, Sha256};

use super::world::EVE;
use super::*;
use crate::app::agreement::NEWEST;
use crate::tables::{ALL, DAILY_USES, OWNED, PEOPLE};

const NEW: &str = "auth0|new";
const SHOW: TitleId = TitleId::Show(BLACK_SAILS);
const FILM: TitleId = TitleId::Film(CASINO_ROYALE);
const CLOSED: AccountStanding = AccountStanding::Closed { erase_at: 0 };

/// The version of the agreement and a fingerprint of its points. A change
/// to them fails here. If it changes what somebody agrees to, raise
/// `version`, rewrite `changed` and write both here; for a typo, write the
/// new fingerprint alone (standards AGR-103).
const WORDS: (u32, &str) = (
    1,
    "703143ac1a6c37bed15ddddcb08f34118bf71d8160430d5b2d312f058f5569e6",
);

impl World {
    /// Ada and Bob share, with something of every kind between them.
    fn shared() -> Self {
        let world = Self::new();
        for account in [ADA, BOB] {
            assert_eq!(world.add(account, SHOW), 200);
        }
        let link = world.ask(ADA, "POST", "/api/partner/invite", "").body;
        assert_eq!(world.ask(BOB, "POST", "/api/partner", &link).status, 200);
        assert_eq!(world.add(ADA, FILM), 200);
        let suggest = json!({ "id": FILM });
        assert_eq!(world.post(ADA, "/api/partner/suggestions", &suggest), 200);
        let mark = json!({ "id": SHOW, "on": true });
        assert_eq!(world.post(BOB, "/api/partner/together", &mark), 200);
        let first = What::Episode {
            show: BLACK_SAILS,
            episode: world.episodes(BLACK_SAILS)[0],
        };
        let ahead = Mark {
            go_ahead: true,
            ..watched(first)
        };
        assert_eq!(world.post(ADA, "/api/watched", &ahead), 200);
        world
    }

    fn export(&self, account: &str) -> serde_json::Value {
        self.get(account, "/api/export")
    }

    fn since(&self, account: &str) -> Option<cued_core::Day> {
        self.get::<Sharing>(account, "/api/partner").since
    }
}

#[test]
fn a_change_to_the_agreement_is_a_new_version_on_purpose() {
    let newest = NEWEST.as_ref().unwrap();
    let words = crate::app::hex(&Sha256::digest(newest.points.join("\n")));
    assert_eq!((newest.version, words.as_str()), WORDS);
    assert_ne!(newest.changed.trim(), "");
}

#[test]
fn cued_015_nothing_new_is_kept_or_shared_until_they_agree() {
    let world = World::new();
    assert_eq!(world.add(BOB, SHOW), 200);
    let link = world.ask(BOB, "POST", "/api/partner/invite", "").body;
    let shown: Agreement = world.get(NEW, "/api/agreement");
    assert_eq!(shown.agreed, None);

    let add = json!({ "id": SHOW }).to_string();
    let tick = serde_json::to_string(&watched(season(BLACK_SAILS, 1))).unwrap();
    let refused = |account| {
        for (path, body) in [
            ("/api/watchlist", &add),
            ("/api/watched", &tick),
            ("/api/partner/invite", &String::new()),
            ("/api/partner", &link),
            ("/api/partner/suggestions", &add),
        ] {
            let answer = world.ask(account, "POST", path, body);
            assert_eq!(answer.status, 409, "{path}: {}", answer.body);
            assert!(answer.body.contains("agree"), "{path}: {}", answer.body);
        }
    };
    refused(NEW);
    // Only to the version that is there now.
    let other = json!({ "version": shown.version + 1 });
    assert_eq!(world.post(NEW, "/api/agreement", &other), 409);
    refused(NEW);
    assert!(!world.dump("list_items").contains(NEW));

    world.agree(NEW);
    let shown: Agreement = world.get(NEW, "/api/agreement");
    assert_eq!(shown.agreed, Some(shown.version));
    assert_eq!(world.add(NEW, SHOW), 200);
}

#[test]
fn cued_017_an_older_agreement_never_stands_between_a_person_and_their_data() {
    let world = World::shared();
    let older = Insert::row(&PEOPLE)
        .value("account_id", ADA)
        .value("agreed_version", 0)
        .value("agreed_at_ms", 0)
        .or_update(&["agreed_version"]);
    world.write(&[older.into()]).unwrap();
    assert_eq!(world.add(ADA, show_id(SHERLOCK)), 409);

    // Seeing, downloading, clearing a tick, taking off, ending it.
    assert_eq!(world.list(ADA).len(), 2);
    assert_eq!(world.export(ADA)["watched"][0]["season"], 1);
    world.undo(ADA, What::Show { show: BLACK_SAILS });
    assert_eq!(world.seen(ADA), []);
    let lift = json!({ "id": SHOW, "on": false });
    assert_eq!(world.post(ADA, "/api/partner/together", &lift), 200);
    assert_eq!(world.delete(ADA, &format!("/api/watchlist/{FILM}")), 200);
    assert_eq!(world.delete(ADA, "/api/partner"), 200);
    assert_eq!(world.since(BOB), None);
}

#[test]
fn cued_017_the_download_has_everything_kept_by_name_and_nobody_elses() {
    let world = World::shared();
    let hers = world.export(ADA);
    assert_eq!(hers["watchlist"][0]["title"], "Casino Royale");
    assert_eq!(hers["watchlist"][1]["title"], "Black Sails");
    let seen = &hers["watched"][0];
    assert_eq!(seen["title"], "Black Sails");
    assert_eq!((&seen["season"], &seen["episode"]), (&json!(1), &json!(1)));
    assert_eq!(seen["went_ahead"], true);
    assert_eq!(seen["on"], "2026-12-31");
    assert_eq!(hers["sharing_since"], "2026-12-31");
    assert_eq!(hers["you_suggested"][0]["state"], "waiting");
    assert_eq!(hers["together_only"][0]["title"], "Black Sails");
    assert_eq!(hers["agreed"]["version"], 1);
    assert!(hers["counts"].as_array().unwrap().len() >= 3);

    let his = world.export(BOB);
    assert_eq!(his["watched"], json!([]));
    assert_eq!(his["your_partner_suggested"][0]["title"], "Casino Royale");
    assert!(!his.to_string().contains("auth0|"), "{his}");
    // Every table about a person is in it, by a test that knows them all.
    assert_eq!(OWNED.len(), 8);

    // It asks no title source, so it works while they are down.
    world.break_source("");
    assert_eq!(world.export(ADA), hers);
}

#[test]
fn cued_017_deleting_the_account_ends_sharing_at_once_and_hides_everything() {
    let world = World::shared();
    world.stand(ADA, CLOSED);
    assert!(world.closed(ADA));
    assert_eq!(world.list(ADA), []);
    // Bob keeps his own list, sees nothing of hers and can pair again.
    assert_eq!(world.since(BOB), None);
    let refused = world.ask(BOB, "GET", "/api/partner/lists", "");
    assert_eq!(refused.status, 409);
    assert_eq!(world.list(BOB), [SHOW]);
    for table in ["partners", "suggestions", "together_only"] {
        assert_eq!(world.dump(table), "", "{table}");
    }
    let link = world.ask(EVE, "POST", "/api/partner/invite", "").body;
    assert_eq!(world.ask(BOB, "POST", "/api/partner", &link).status, 200);

    // Asked twice, as the account service may.
    world.stand(ADA, CLOSED);
    assert!(world.since(BOB).is_some());
}

#[test]
fn cued_017_keeping_the_account_brings_the_lists_back_and_not_the_partner() {
    let world = World::shared();
    world.stand(ADA, CLOSED);
    world.stand(ADA, AccountStanding::Open);
    assert!(!world.closed(ADA));
    assert_eq!(world.list(ADA), [FILM, SHOW]);
    assert_eq!(world.seen(ADA).len(), 1);
    assert_eq!((world.since(ADA), world.since(BOB)), (None, None));

    // Nor a link she had made.
    let link = world.ask(ADA, "POST", "/api/partner/invite", "").body;
    world.stand(ADA, CLOSED);
    world.stand(ADA, AccountStanding::Open);
    assert_eq!(world.ask(BOB, "POST", "/api/partner", &link).status, 409);
}

#[test]
fn cued_017_erasing_leaves_no_row_about_the_person() {
    for closed_first in [true, false] {
        let world = World::shared();
        if closed_first {
            world.stand(ADA, CLOSED);
        }
        world.stand(ADA, AccountStanding::Erase);
        for table in ALL {
            let rows = world.dump(table.name);
            assert!(!rows.contains(ADA), "{}: {rows}", table.name);
        }
        assert!(!world.dump("product_db_deletions").contains(ADA));
        assert_eq!(world.list(BOB), [SHOW]);
    }
}

#[test]
fn a_burst_of_searches_waits_its_turn_and_never_passes_a_source_s_limit() {
    let mut world = World::new();
    world.hurry();
    let statuses: Vec<String> = (0..60)
        .map(|n| {
            let account = [ADA, BOB, EVE][n % 3];
            world
                .ask(account, "GET", &format!("/api/search?q=film {n}"), "")
                .body
        })
        .collect();
    for (host, most, window_ms) in [("tvmaze", 20, 10_000), ("wikidata", 10, 60_000)] {
        let sent = world.sent_ms(host);
        for (i, start) in sent.iter().enumerate() {
            let within = sent[i..].iter().filter(|at| **at < start + window_ms);
            assert!(within.count() <= most, "{host} at {start}: {sent:?}");
        }
        // More than the limit alone went out, because some waited.
        assert!(sent.len() >= most, "{host}: {sent:?}");
    }
    let tvmaze = world.sent_ms("tvmaze");
    assert_eq!(tvmaze.len(), 20, "{tvmaze:?}");
    // The rest are told which source is busy.
    assert!(statuses[59].contains("TVmaze") && statuses[59].contains("Wikidata"));
}

#[test]
fn one_person_can_t_use_up_what_everyone_shares() {
    let world = World::new();
    let used = |what: &str, uses: i64| {
        let row = Insert::row(&DAILY_USES)
            .value("account_id", ADA)
            .value("what", what)
            .value("day", 1_798_697_600_i64 / 86_400)
            .value("uses", uses)
            .or_update(&["day", "uses"]);
        world.write(&[row.into()]).unwrap();
    };
    world.mark(ADA, season(BLACK_SAILS, 1));
    used("save", 2_999);
    let refused = world.ask(
        ADA,
        "POST",
        "/api/watchlist",
        &json!({ "id": SHOW }).to_string(),
    );
    assert_eq!(refused.status, 200, "{}", refused.body);
    let mark = serde_json::to_string(&watched(season(BLACK_SAILS, 2))).unwrap();
    assert_eq!(world.ask(ADA, "POST", "/api/watched", &mark).status, 429);
    // Undoing still works, and so does everyone else.
    world.undo(ADA, season(BLACK_SAILS, 1));
    world.mark(BOB, season(BLACK_SAILS, 2));

    used("lookup", 300);
    let search = |account: &str, words: &str| {
        let path = format!("/api/search?q={words}");
        world.ask(account, "GET", &path, "").status
    };
    assert_eq!(search(ADA, "sherlock"), 429);
    assert_eq!(search(BOB, "sherlock"), 200);
    // What Cued has already isn't a lookup.
    assert_eq!(search(ADA, "sherlock"), 200);
}

/// The most one tap writes, against what Cued may write in a day
/// (docs/cost.toml).
#[test]
fn ticking_a_long_show_is_one_row_an_episode_and_little_more() {
    let world = World::new();
    world.page(ADA, show_id(ONE_PIECE));
    let before = world.rows_written();
    let episodes = world.episodes(BLACK_SAILS).len();
    let read = world.rows_written();
    world.mark(ADA, What::Show { show: BLACK_SAILS });
    let ticked = world.rows_written() - read;
    assert!(read > before);
    assert!(
        ticked <= episodes + 2,
        "{ticked} rows for {episodes} episodes"
    );
}
