//! Two partners: links, what each sees, suggestions and together-only.

use cued_core::suggestion::State;
use cued_wire::{Invited, Marked, PartnerLists, Sharing, TheirTitle, Together, WithPartner};

use product_db::Insert;

use super::*;
use crate::app::tests::world::EVE;

const FILM: TitleId = TitleId::Film(CASINO_ROYALE);
const DAYS: u64 = 24;

impl World {
    /// A link of `maker`'s, as its secret.
    fn link(&self, maker: &str) -> String {
        let answer = self.ask(maker, "POST", "/api/partner/invite", "");
        assert_eq!(answer.status, 200, "{}", answer.body);
        let made: Invited = serde_json::from_str(&answer.body).unwrap();
        made.secret
    }

    fn open_link(&self, account: &str, secret: &str) -> u16 {
        let body = json!({ "secret": secret });
        let checked = self.post(account, "/api/partner/invite/check", &body);
        let accepted = self.post(account, "/api/partner", &body);
        // The page before accepting never promises what accepting refuses.
        assert_eq!(checked, accepted);
        accepted
    }

    fn pair(&self) {
        let secret = self.link(ADA);
        assert_eq!(self.open_link(BOB, &secret), 200);
    }

    fn sharing(&self, account: &str) -> Sharing {
        self.get(account, "/api/partner")
    }

    fn lists(&self, account: &str) -> PartnerLists {
        self.get(account, "/api/partner/lists")
    }

    fn with(&self, account: &str, id: TitleId) -> WithPartner {
        self.page(account, id).partner.unwrap()
    }

    fn suggest(&self, account: &str, id: TitleId) -> u16 {
        self.post(account, "/api/partner/suggestions", &json!({ "id": id }))
    }

    fn answer(&self, account: &str, id: TitleId, answer: &str) -> u16 {
        let body = json!({ "id": id, "answer": answer });
        self.post(account, "/api/partner/suggestions/answer", &body)
    }

    fn together(&self, account: &str, id: TitleId, on: bool) -> u16 {
        self.post(
            account,
            "/api/partner/together",
            &json!({ "id": id, "on": on }),
        )
    }

    fn tick(&self, account: &str, what: What, go_ahead: bool) -> Marked {
        let mark = Mark {
            go_ahead,
            ..watched(what)
        };
        let body = serde_json::to_string(&mark).unwrap();
        let answer = self.ask(account, "POST", "/api/watched", &body);
        assert_eq!(answer.status, 200, "{}", answer.body);
        serde_json::from_str(&answer.body).unwrap()
    }
}

fn ids(titles: &[TheirTitle]) -> Vec<TitleId> {
    titles.iter().map(|title| title.card.id).collect()
}

#[test]
fn cued_007_a_link_works_once_and_only_its_hash_is_kept() {
    let world = World::new();
    let secret = world.link(ADA);
    assert!(world.sharing(ADA).invite_ends_ms.is_some());
    assert!(!world.dump("invites").contains(&secret));

    assert_eq!(world.open_link(BOB, &secret), 200);
    for account in [ADA, BOB] {
        let sharing = world.sharing(account);
        assert!(sharing.since.is_some());
        assert_eq!(sharing.invite_ends_ms, None);
    }
    assert_eq!(world.dump("invites"), "");
    // Used up.
    assert_eq!(world.open_link(EVE, &secret), 409);
    assert_eq!(world.sharing(EVE), Sharing::default());
}

#[test]
fn cued_007_an_expired_canceled_replaced_wrong_or_own_link_pairs_nobody() {
    let mut world = World::new();
    let refused = |world: &World, account: &str, secret: &str, words: &str| {
        let body = json!({ "secret": secret }).to_string();
        let answer = world.ask(account, "POST", "/api/partner", &body);
        assert_eq!(answer.status, 409);
        assert!(answer.body.contains(words), "{}", answer.body);
        assert_eq!(world.dump("partners"), "");
    };
    let gone = "This link no longer works";
    refused(&world, BOB, "made-up", gone);

    let own = world.link(ADA);
    refused(&world, ADA, &own, "This is your own link");

    assert_eq!(world.delete(ADA, "/api/partner/invite"), 200);
    refused(&world, BOB, &own, gone);
    assert_eq!(world.sharing(ADA).invite_ends_ms, None);

    let first = world.link(ADA);
    let second = world.link(ADA);
    refused(&world, BOB, &first, gone);

    world.later(7 * DAYS);
    refused(&world, BOB, &second, gone);
    assert_eq!(world.sharing(ADA).invite_ends_ms, None);
    // And the hourly run forgets it.
    assert_ne!(world.dump("invites"), "");
    world.refresh().unwrap();
    assert_eq!(world.dump("invites"), "");
}

#[test]
fn cued_007_a_link_works_until_its_seventh_day() {
    let mut world = World::new();
    let secret = world.link(ADA);
    world.later(7 * DAYS - 1);
    assert_eq!(world.open_link(BOB, &secret), 200);
}

#[test]
fn only_so_many_links_and_suggestions_a_day() {
    let mut world = World::new();
    for _ in 0..10 {
        world.link(ADA);
    }
    let make = |world: &World| world.ask(ADA, "POST", "/api/partner/invite", "");
    let answer = make(&world);
    assert_eq!(answer.status, 429);
    assert!(answer.body.contains("tomorrow"), "{}", answer.body);
    // Canceling doesn't start the count again; the next day does.
    world.delete(ADA, "/api/partner/invite");
    assert_eq!(make(&world).status, 429);
    world.later(DAYS);
    assert_eq!(make(&world).status, 200);

    world.pair();
    world.add(ADA, FILM);
    for _ in 0..50 {
        assert_eq!(world.suggest(ADA, FILM), 200);
        assert_eq!(world.answer(BOB, FILM, "reject"), 200);
    }
    assert_eq!(world.suggest(ADA, FILM), 429);
}

#[test]
fn cued_008_a_person_with_a_partner_neither_makes_nor_accepts_a_link() {
    let world = World::new();
    let earlier = world.link(BOB);
    let eves = world.link(EVE);
    world.pair();
    assert_eq!(
        world.ask(ADA, "POST", "/api/partner/invite", "").status,
        409
    );
    assert_eq!(world.open_link(BOB, &eves), 409);
    // The link Bob made before he had a partner.
    assert_eq!(world.open_link(EVE, &earlier), 409);
    assert_eq!(world.sharing(EVE).since, None);
}

#[test]
fn cued_008_the_database_itself_allows_one_partner() {
    let world = World::new();
    world.pair();
    // As a second link, accepted at the same moment, would write it.
    let row = Insert::row(&crate::tables::PARTNERS)
        .value("account_id", ADA)
        .value("partner_id", EVE)
        .value("since", "2026-12-31");
    assert!(world.write(&[row.into()]).is_err());
}

#[test]
fn cued_008_either_ends_it_and_what_was_between_them_goes() {
    let world = World::new();
    world.pair();
    for account in [ADA, BOB] {
        world.add(account, FILM);
        world.add(account, show_id(BLACK_SAILS));
    }
    world.add(ADA, show_id(ONE_PIECE));
    assert_eq!(world.suggest(ADA, show_id(ONE_PIECE)), 200);
    assert_eq!(world.together(BOB, show_id(BLACK_SAILS), true), 200);
    let first = season(BLACK_SAILS, 1);
    assert_eq!(world.tick(BOB, first, true), Marked::Done);

    // The one who accepted ends it, without the other.
    assert_eq!(world.delete(BOB, "/api/partner"), 200);
    for account in [ADA, BOB] {
        assert_eq!(world.sharing(account), Sharing::default());
        let refused = world.ask(account, "GET", "/api/partner/lists", "");
        assert_eq!(refused.status, 409);
        assert_eq!(world.page(account, FILM).partner, None);
    }
    for table in ["partners", "suggestions", "together_only"] {
        assert_eq!(world.dump(table), "", "{table}");
    }
    assert!(!world.dump("watched").contains(r#""went_ahead":1"#));
    // Each keeps their own.
    assert_eq!(world.list(ADA).len(), 3);
    assert_eq!(world.list(BOB).len(), 2);
    assert_eq!(world.seen(BOB).len(), 1);
    // Ending it twice is fine, and they can pair again.
    assert_eq!(world.delete(ADA, "/api/partner"), 200);
    world.pair();
    assert_eq!(
        world.with(ADA, show_id(BLACK_SAILS)).together,
        Together::default()
    );
}

#[test]
fn cued_009_a_partner_sees_the_list_and_what_was_watched_and_nobody_else_does() {
    let mut world = World::new();
    world.add(ADA, show_id(BLACK_SAILS));
    world.mark(ADA, season(BLACK_SAILS, 1));
    world.later(1);
    world.mark(
        ADA,
        What::Film {
            film: CASINO_ROYALE,
        },
    );
    world.pair();

    let lists = world.lists(BOB);
    assert_eq!(ids(&lists.watchlist), [show_id(BLACK_SAILS)]);
    let progress = lists.watchlist[0].progress.unwrap();
    assert_eq!((progress.watched, progress.released), (8, 38));
    assert_eq!(ids(&lists.watched), [FILM, show_id(BLACK_SAILS)]);
    assert!(lists.watched[0].on.is_some());
    // Bob has watched nothing, and Up next stays his own (CUED-004).
    assert_eq!(world.lists(ADA), PartnerLists::default());
    assert_eq!(world.next(BOB), []);

    // Eve has no way to ask for either's.
    let refused = world.ask(EVE, "GET", "/api/partner/lists", "");
    assert_eq!(refused.status, 409);
    assert!(!refused.body.contains("Black Sails"));

    // The very next request after it ends is refused.
    world.delete(ADA, "/api/partner");
    assert_eq!(world.ask(BOB, "GET", "/api/partner/lists", "").status, 409);
}

#[test]
fn cued_009_a_partner_changes_nothing_of_yours() {
    let world = World::new();
    world.pair();
    world.add(ADA, show_id(BLACK_SAILS));
    world.mark(ADA, season(BLACK_SAILS, 1));
    world.delete(BOB, &format!("/api/watchlist/{}", show_id(BLACK_SAILS)));
    world.undo(BOB, What::Show { show: BLACK_SAILS });
    assert_eq!(world.list(ADA), [show_id(BLACK_SAILS)]);
    assert_eq!(world.seen(ADA).len(), 1);
}

#[test]
fn cued_009_half_a_partnership_shows_nothing() {
    let world = World::new();
    world.add(ADA, FILM);
    // A row that says Eve shares with Ada, when Ada's own says nothing.
    let row = Insert::row(&crate::tables::PARTNERS)
        .value("account_id", EVE)
        .value("partner_id", ADA)
        .value("since", "2026-12-31");
    world.write(&[row.into()]).unwrap();
    assert_eq!(world.sharing(EVE).since, None);
    assert_eq!(world.ask(EVE, "GET", "/api/partner/lists", "").status, 409);
}

#[test]
fn cued_010_their_title_joins_yours_and_each_list_says_what_both_have() {
    let world = World::new();
    world.pair();
    world.add(ADA, FILM);
    world.add(ADA, show_id(BLACK_SAILS));
    assert_eq!(world.lists(BOB).watchlist[1].yours, Standing::Neither);
    assert_eq!(world.add(BOB, FILM), 200);
    assert_eq!(world.lists(BOB).watchlist[1].yours, Standing::Listed);

    let theirs = |account| -> Vec<Standing> {
        let listed: Vec<Listed> = world.get(account, "/api/watchlist");
        listed.iter().map(|listed| listed.theirs).collect()
    };
    assert_eq!(theirs(ADA), [Standing::Neither, Standing::Listed]);
    assert_eq!(theirs(BOB), [Standing::Listed]);
    assert_eq!(world.with(BOB, FILM).theirs, Standing::Listed);

    // It stays Bob's when Ada takes hers off, and when sharing ends.
    world.delete(ADA, &format!("/api/watchlist/{FILM}"));
    assert_eq!(theirs(BOB), [Standing::Neither]);
    world.delete(ADA, "/api/partner");
    assert_eq!(world.list(BOB), [FILM]);
}

#[test]
fn cued_011_a_suggestion_joins_only_when_accepted() {
    let world = World::new();
    world.pair();
    // Only what is on your own list.
    assert_eq!(world.suggest(ADA, FILM), 409);
    world.add(ADA, FILM);
    assert_eq!(world.suggest(ADA, FILM), 200);
    assert_eq!(world.suggest(ADA, FILM), 409, "still waiting");
    assert_eq!(world.list(BOB), []);
    assert!(world.with(BOB, FILM).offered);
    assert_eq!(world.with(ADA, FILM).sent, Some(State::Waiting));
    // Only the one it was suggested to answers.
    assert_eq!(world.answer(ADA, FILM, "accept"), 404);

    assert_eq!(world.answer(BOB, FILM, "reject"), 200);
    assert_eq!(world.answer(BOB, FILM, "accept"), 409, "answered already");
    assert_eq!(world.list(BOB), []);
    assert_eq!(world.lists(ADA).sent[0].state, State::Rejected);

    assert_eq!(
        world.suggest(ADA, FILM),
        200,
        "rejected can be suggested again"
    );
    assert_eq!(world.answer(BOB, FILM, "accept"), 200);
    assert_eq!(world.list(BOB), [FILM]);
    assert_eq!(world.lists(ADA).sent[0].state, State::Accepted);
    assert_eq!(world.suggest(ADA, FILM), 409, "already on his list");
}

#[test]
fn cued_012_waiting_suggestions_are_counted_until_answered() {
    let world = World::new();
    world.pair();
    let titles = [FILM, show_id(BLACK_SAILS)];
    for title in titles {
        world.add(ADA, title);
        world.suggest(ADA, title);
    }
    assert_eq!(world.sharing(ADA).waiting, 0);
    assert_eq!(world.sharing(BOB).waiting, 2);
    let offered: Vec<TitleId> = world.lists(BOB).offered.iter().map(|c| c.id).collect();
    assert_eq!(offered, [show_id(BLACK_SAILS), FILM]);
    world.answer(BOB, FILM, "accept");
    assert_eq!(world.sharing(BOB).waiting, 1);
    world.answer(BOB, show_id(BLACK_SAILS), "reject");
    assert_eq!(world.sharing(BOB).waiting, 0);
}

#[test]
fn cued_013_a_together_only_title_asks_before_it_records() {
    let world = World::new();
    let show = show_id(BLACK_SAILS);
    world.pair();
    for account in [ADA, BOB] {
        world.add(account, show);
        world.add(account, FILM);
    }
    world.together(ADA, show, true);
    world.together(ADA, FILM, true);
    let episode = What::Episode {
        show: BLACK_SAILS,
        episode: world.episodes(BLACK_SAILS)[0],
    };
    let film = What::Film {
        film: CASINO_ROYALE,
    };
    for what in [
        film,
        episode,
        season(BLACK_SAILS, 1),
        What::Show { show: BLACK_SAILS },
    ] {
        assert_eq!(world.tick(BOB, what, false), Marked::TogetherOnly);
    }
    assert_eq!(world.seen(BOB), []);
    assert_eq!(world.with(ADA, show).together.went_ahead, None);

    // Going ahead records it, and Ada sees that he did.
    assert_eq!(world.tick(BOB, season(BLACK_SAILS, 1), true), Marked::Done);
    assert_eq!(world.seen(BOB)[0].progress.unwrap().watched, 8);
    assert!(world.with(ADA, show).together.went_ahead.is_some());
    assert_eq!(world.with(BOB, show).together.went_ahead, None);
    let listed: Vec<Listed> = world.get(ADA, "/api/watchlist");
    assert!(listed[1].together.went_ahead.is_some());
    // What is already recorded needs no question.
    assert_eq!(world.tick(BOB, episode, false), Marked::Done);

    // Once she has watched the same, there is nothing left to tell.
    assert_eq!(world.tick(ADA, season(BLACK_SAILS, 1), true), Marked::Done);
    assert_eq!(world.with(ADA, show).together.went_ahead, None);
    // Undoing never asks.
    world.undo(BOB, season(BLACK_SAILS, 1));
    assert_eq!(world.seen(BOB), []);
}

#[test]
fn cued_014_either_sets_or_lifts_the_mark_on_a_title_both_have() {
    let world = World::new();
    world.pair();
    world.add(ADA, FILM);
    assert_eq!(world.together(ADA, FILM, true), 409, "only she has it");
    world.add(BOB, FILM);
    for (sets, lifts) in [(ADA, BOB), (BOB, ADA)] {
        assert_eq!(world.together(sets, FILM, true), 200);
        for account in [ADA, BOB] {
            assert!(world.with(account, FILM).together.only);
            let listed: Vec<Listed> = world.get(account, "/api/watchlist");
            assert!(listed[0].together.only);
            assert!(world.lists(account).watchlist[0].together.only);
        }
        assert_eq!(world.together(lifts, FILM, false), 200);
        for account in [ADA, BOB] {
            assert!(!world.with(account, FILM).together.only);
        }
    }
    // Taking it off either list lifts it, and adding it back doesn't set it.
    world.together(ADA, FILM, true);
    world.delete(BOB, &format!("/api/watchlist/{FILM}"));
    world.add(BOB, FILM);
    assert!(!world.with(ADA, FILM).together.only);
    // With nobody to share with there is nothing to mark.
    assert_eq!(world.together(EVE, FILM, true), 409);
}
