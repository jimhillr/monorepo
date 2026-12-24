//! What the educator persona finds to look at: a sample school with one
//! class of three made-up learners, two of whom have practiced. The class
//! has learners of its own, so ending it never touches the sample family's.
//! My class shows it because the persona turns `school_accounts` on for
//! itself (`../../../../authz/personas.toml`).

use product_db::{Delete, Insert, Op, Write};

use super::id;
use crate::guardians::at;
use crate::guardians::tables::{GUARDIANS, LEARNERS};
use crate::programs::tables::LEARNER_PROGRAMS;
use crate::schools::check::august_31_after;
use crate::schools::tables::{
    CLASS_LETTERS, CLASSES, PICTURE_CODES, SCHOOL_EDUCATORS, SCHOOL_LEARNERS, SCHOOLS,
};

const DAY: u64 = 24 * 60 * 60;

/// How long the class still runs, about half a school year.
const CLASS_DAYS: u64 = 150;

/// One learner of the class: nickname, picture, and the tries and passes
/// on each letter they practiced.
type SampleLearner = (
    &'static str,
    &'static str,
    &'static [(&'static str, i64, i64)],
);

const LEARNERS_: [SampleLearner; 3] = [
    ("Sample Cam", "cat", &[("a", 4, 3), ("b", 2, 1)]),
    ("Sample Dan", "dog", &[("a", 1, 1)]),
    ("Sample Fay", "frog", &[]),
];

fn learner_id(sub: &str, n: usize) -> String {
    id(sub, &format!("class learner {n}"))
}

/// The deletes that make room for a fresh load, whoever else joined the
/// school or claimed a learner since: the sample school and its learners.
pub(super) fn clear(sub: &str) -> Vec<Write> {
    let school = id(sub, "school");
    let mut writes: Vec<Write> = [
        &SCHOOLS,
        &SCHOOL_EDUCATORS,
        &CLASSES,
        &SCHOOL_LEARNERS,
        &PICTURE_CODES,
    ]
    .map(|table| {
        Delete::rows(table)
            .filter("school_id", Op::Eq, school.as_str())
            .into()
    })
    .into();
    for n in 0..LEARNERS_.len() {
        writes.extend(
            [&LEARNERS, &GUARDIANS, &LEARNER_PROGRAMS, &CLASS_LETTERS].map(|table| {
                Delete::rows(table)
                    .filter("learner_id", Op::Eq, learner_id(sub, n))
                    .into()
            }),
        );
    }
    writes
}

/// The sample school, class and learners of `sub`, a sample account, for a
/// persona started at `now`.
pub(super) fn load(sub: &str, now: u64) -> Vec<Write> {
    let (school, class) = (id(sub, "school"), id(sub, "class"));
    let ends_at = now + CLASS_DAYS * DAY;
    let terms = crate::schools::Notice::committed().map_or(0, |n| n.version);
    let mut writes: Vec<Write> = vec![
        Insert::row(&SCHOOLS)
            .value("school_id", school.as_str())
            .value("name", "Sample School")
            .value("made_by", sub)
            .value("made_at", at(now))
            .value("terms", i64::from(terms))
            .value("agreed_at", at(now))
            .into(),
        Insert::row(&SCHOOL_EDUCATORS)
            .value("school_id", school.as_str())
            .value("educator_sub", sub)
            .value("since", at(now))
            .into(),
        Insert::row(&CLASSES)
            .value("class_id", class.as_str())
            .value("school_id", school.as_str())
            .value("name", "Sample class")
            .value("ends_at", at(ends_at))
            .value("delete_at", at(august_31_after(ends_at)))
            .value("made_by", sub)
            .value("made_at", at(now))
            .into(),
    ];
    for (n, (nickname, avatar, letters)) in LEARNERS_.into_iter().enumerate() {
        let learner = learner_id(sub, n);
        writes.push(
            Insert::row(&LEARNERS)
                .value("learner_id", learner.as_str())
                .value("nickname", nickname)
                .value("avatar", avatar)
                .value("consent_level", 0)
                .value("created_by", sub)
                .value("created_at", at(now))
                .value("paused", 0)
                .into(),
        );
        writes.push(
            Insert::row(&SCHOOL_LEARNERS)
                .value("learner_id", learner.as_str())
                .value("class_id", class.as_str())
                .value("school_id", school.as_str())
                .value("educator_sub", sub)
                .value("since", at(now))
                .value("claimed", 0)
                .into(),
        );
        for &(letter, tries, passes) in letters {
            writes.push(
                Insert::row(&CLASS_LETTERS)
                    .value("learner_id", learner.as_str())
                    .value("class_id", class.as_str())
                    .value("expression", letter)
                    .value("level", "letter")
                    .value("tries", tries)
                    .value("passes", passes)
                    .value("last_at", at(now.saturating_sub(DAY)))
                    .into(),
            );
        }
    }
    writes
}
