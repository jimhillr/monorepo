//! The pages a teacher opens, at the most learners they may have: D1
//! answers at most 1,000 queries a request
//! (<https://developers.cloudflare.com/d1/platform/limits/>), so neither
//! page may ask once a learner.

use std::cell::Cell;

use product_db::Error;
use serde::de::DeserializeOwned;

use super::tests::{TEA, confirm};
use super::wire::SchoolsPage;
use super::*;
use crate::access::tests::{NOW, run};
use crate::feedback::tests::Sqlite;
use crate::programs;
use crate::programs::wire::{ProgramsPage, Via};

/// The most queries either page may make for the most learners.
const MOST_QUERIES: usize = 70;

/// Counts the reads that reach the database.
struct Counted<'a> {
    db: &'a Sqlite,
    reads: Cell<usize>,
}

impl Db for Counted<'_> {
    async fn all<T: DeserializeOwned>(&self, query: &Select) -> Result<Vec<T>, Error> {
        self.reads.set(self.reads.get() + 1);
        self.db.all(query).await
    }

    async fn write(&self, writes: &[Write]) -> Result<(), Error> {
        self.db.write(writes).await
    }
}

/// `TEA` with `schools` schools of `classes` classes of `learners`
/// learners. Every third learner practices Tea's own program, every third
/// another teacher's, and each school's first class has picture codes on.
fn seeded(schools: usize, classes: usize, learners: usize) -> Sqlite {
    let db = Sqlite::new();
    confirm(&db, TEA, "educator");
    db.batch(&format!(
        "WITH RECURSIVE s(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM s WHERE i < {schools})
         INSERT INTO blue_eel_schools (school_id, name, made_by, made_at, terms, agreed_at)
         SELECT 's' || i, 'School ' || i, '{TEA}', {NOW}, 1, {NOW} FROM s;
         INSERT INTO blue_eel_school_educators (school_id, educator_sub, since)
         SELECT school_id, '{TEA}', {NOW} - CAST(substr(school_id, 2) AS INTEGER) FROM blue_eel_schools;
         WITH RECURSIVE c(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM c WHERE i < {classes})
         INSERT INTO blue_eel_classes (class_id, school_id, name, school_year, made_by, made_at)
         SELECT school_id || 'c' || i, school_id, 'Room ' || i, '2026-27', '{TEA}', {NOW} - i
         FROM blue_eel_schools, c;
         INSERT INTO blue_eel_class_picture_codes (class_id, school_id, seed, set_by, set_at)
         SELECT class_id, school_id, 'seed', '{TEA}', {NOW} FROM blue_eel_classes WHERE name = 'Room 1';
         WITH RECURSIVE l(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM l WHERE i < {learners})
         INSERT INTO blue_eel_school_learners (learner_id, class_id, school_id, educator_sub, since, claimed)
         SELECT class_id || 'l' || i, class_id, school_id, '{TEA}', {NOW} - i, i = 1
         FROM blue_eel_classes, l;
         INSERT INTO blue_eel_learners (learner_id, nickname, avatar, consent_level, created_by, created_at, paused)
         SELECT learner_id, 'Pupil ' || learner_id, 'owl', 0, '{TEA}', {NOW}, 0 FROM blue_eel_school_learners;
         INSERT INTO blue_eel_programs (program_id, owner_sub, name, practice, technique, made_at, changed_at)
         VALUES ('p0', '{TEA}', 'Mine', 'b,d', '', {NOW}, {NOW}),
                ('p1', 'auth0|other', 'Theirs', 'p,q', '', {NOW}, {NOW});
         INSERT INTO blue_eel_learner_programs (learner_id, program_id, set_by, set_at)
         SELECT learner_id, 'p' || (({NOW} - since) % 3), '{TEA}', {NOW}
         FROM blue_eel_school_learners WHERE ({NOW} - since) % 3 < 2;"
    ));
    db
}

/// `TEA`'s schools page, and how many queries it took.
fn schools_page(db: &Sqlite) -> (SchoolsPage, usize) {
    let db = Counted {
        db,
        reads: Cell::new(0),
    };
    let request = Request {
        sub: TEA,
        verified: true,
        method: "GET",
        body: "",
        now: NOW,
        random: &[1; 32],
    };
    let answer = run(handle(&db, request));
    assert_eq!(answer.status, 200, "{}", answer.body);
    (serde_json::from_str(&answer.body).unwrap(), db.reads.get())
}

/// `TEA`'s programs page, and how many queries it took.
fn programs_page(db: &Sqlite) -> (ProgramsPage, usize) {
    let db = Counted {
        db,
        reads: Cell::new(0),
    };
    let request = programs::Request {
        sub: TEA,
        verified: true,
        method: "GET",
        body: "",
        now: NOW,
        random: &[1; 32],
    };
    let answer = run(programs::handle(&db, request));
    assert_eq!(answer.status, 200, "{}", answer.body);
    (serde_json::from_str(&answer.body).unwrap(), db.reads.get())
}

#[test]
fn both_pages_open_for_a_teacher_with_the_most_learners() {
    let db = seeded(MAX_SCHOOLS, MAX_CLASSES, MAX_CLASS_LEARNERS);
    let most = MAX_SCHOOLS * MAX_CLASSES * MAX_CLASS_LEARNERS;

    let (page, reads) = schools_page(&db);
    let classes = page.schools.iter().flat_map(|s| &s.classes);
    assert_eq!(classes.map(|c| c.learners.len()).sum::<usize>(), most);
    assert!(reads <= MOST_QUERIES, "the schools page made {reads}");

    let (page, reads) = programs_page(&db);
    assert_eq!(page.learners.len(), most);
    assert!(reads <= MOST_QUERIES, "the programs page made {reads}");
}

/// A school year goes a class a call, so the fullest class has to fit in
/// one: D1's 1,000 queries, with room for the reads.
#[test]
fn the_fullest_class_is_deleted_in_one_call() {
    let db = seeded(1, 1, MAX_CLASS_LEARNERS);
    let request = Request {
        sub: TEA,
        verified: true,
        method: "POST",
        body: "",
        now: NOW,
        random: &[1; 32],
    };
    let writes = run(delete_class(&db, request, "s1c1")).unwrap();
    assert!(writes.len() <= 900, "{} statements", writes.len());
    run(db.write(&writes)).unwrap();
    assert_eq!(db.count("blue_eel_school_learners"), 0);
    // The one a guardian claimed stays.
    assert_eq!(db.count("blue_eel_learners"), 1);
}

#[test]
fn one_more_learner_is_not_one_more_query() {
    let (small, large) = (seeded(1, 1, 2), seeded(1, 1, 25));
    assert_eq!(schools_page(&small).1, schools_page(&large).1);
    assert_eq!(programs_page(&small).1, programs_page(&large).1);
}

#[test]
fn everyone_is_in_their_own_class_oldest_first_with_their_own_program() {
    let db = seeded(2, 3, 4);
    let (page, _) = schools_page(&db);
    let mut order = Vec::new();
    let schools: Vec<&str> = page.schools.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(schools, ["s2", "s1"], "the first one joined comes first");
    for school in &page.schools {
        assert_eq!(school.educators, 1);
        let rooms: Vec<&str> = school.classes.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(rooms, ["Room 3", "Room 2", "Room 1"]);
        for class in &school.classes {
            assert!(class.id.starts_with(&school.id));
            let ids: Vec<&str> = class.learners.iter().map(|l| l.id.as_str()).collect();
            let expected = [4, 3, 2, 1].map(|i| format!("{}l{i}", class.id));
            assert_eq!(ids, expected);
            for learner in &class.learners {
                assert_eq!(learner.nickname, format!("Pupil {}", learner.id));
                assert_eq!(learner.claimed, learner.id.ends_with("l1"));
                let codes = if class.name == "Room 1" { 3 } else { 0 };
                assert_eq!(learner.pictures.len(), codes);
                order.push(learner.id.clone());
            }
        }
    }
    let (page, _) = programs_page(&db);
    let seen: Vec<String> = page.learners.iter().map(|l| l.id.clone()).collect();
    assert_eq!(seen, order, "both pages list learners in one order");
    for learner in &page.learners {
        assert_eq!(learner.via, Via::School);
        assert_eq!(learner.nickname, format!("Pupil {}", learner.id));
        let program = learner.program.as_ref().map(|p| (p.name.as_str(), p.mine));
        let expected = match learner.id.chars().last() {
            Some('3') => Some(("Mine", true)),
            Some('1' | '4') => Some(("Theirs", false)),
            _ => None,
        };
        assert_eq!(program, expected, "{}", learner.id);
    }
}
