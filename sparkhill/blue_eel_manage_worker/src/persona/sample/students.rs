//! What the educator persona finds to look at: three made-up learners,
//! each shared with it by a made-up guardian. Two have practiced, and one
//! waits for the signed consent form. The learners are its own, so ending
//! their shares never touches the sample family's. My students shows them
//! because the persona turns `learner_sharing` on for itself
//! (`../../../../authz/personas.toml`).

use product_db::{Delete, Insert, Op, Write};

use super::id;
use crate::grants::tables::{GRANTS, LETTERS};
use crate::grants::wire::{Kind, Scope};
use crate::grants::{RequestFields, check, forms, grant_id};
use crate::guardians::at;
use crate::guardians::tables::{GUARDIANS, LEARNERS};
use crate::persona::sample_sub;

const DAY: u64 = 24 * 60 * 60;

/// What each sample family shared.
const SCOPES: [Scope; 3] = [Scope::Progress, Scope::Programs, Scope::Sessions];

/// One sample student: nickname, picture, and the tries and passes
/// on each letter they practiced. One with none waits for their form.
type Student = (
    &'static str,
    &'static str,
    &'static [(&'static str, i64, i64)],
);

const STUDENTS: [Student; 3] = [
    ("Sample Cam", "cat", &[("a", 4, 3), ("b", 2, 1)]),
    ("Sample Dan", "dog", &[("a", 1, 1)]),
    ("Sample Fay", "frog", &[]),
];

/// The learners shared with `sub`.
pub(super) fn learner_ids(sub: &str) -> [String; STUDENTS.len()] {
    std::array::from_fn(|n| id(sub, &format!("student {n}")))
}

/// The made-up guardian of `sub`'s sample students: a sample account nobody
/// signs in to.
fn guardian(sub: &str) -> String {
    sample_sub(&format!("{sub} student guardian"))
}

/// The deletes that make room for a fresh load: everything about
/// the sample students.
pub(super) fn clear(sub: &str) -> Vec<Write> {
    let mut writes = Vec::new();
    for learner in learner_ids(sub) {
        writes.extend(crate::grants::delete_for_learner(&learner));
        writes.extend(crate::programs::delete_for_learner(&learner));
        writes.extend([&LEARNERS, &GUARDIANS].map(|table| {
            Delete::rows(table)
                .filter("learner_id", Op::Eq, learner.as_str())
                .into()
        }));
    }
    writes
}

/// The sample students of `sub`, a sample account, for a persona started
/// at `now`.
pub(super) fn load(sub: &str, now: u64) -> Vec<Write> {
    let guardian = guardian(sub);
    let mut writes: Vec<Write> = Vec::new();
    for (learner, (nickname, avatar, letters)) in learner_ids(sub).iter().zip(STUDENTS) {
        let grant = grant_id(learner, sub);
        let shared = !letters.is_empty();
        writes.extend([
            Insert::row(&LEARNERS)
                .value("learner_id", learner.as_str())
                .value("nickname", nickname)
                .value("avatar", avatar)
                .value("consent_level", if shared { 2 } else { 0 })
                .value("created_by", guardian.as_str())
                .value("created_at", at(now))
                .value("paused", 0)
                .into(),
            Insert::row(&GUARDIANS)
                .value("learner_id", learner.as_str())
                .value("guardian_sub", guardian.as_str())
                .value("since", at(now))
                .into(),
        ]);
        let row = RequestFields {
            learner,
            grantee: sub,
            email: "",
            kind: Kind::Educator,
            scopes: &SCOPES,
        };
        // The row alone: a sample share needs no history of its approval.
        if shared {
            writes.push(granted(row, &grant, &guardian, now));
        } else {
            let mut waits = forms::wait_for_form(row, &guardian, &guardian, "", now);
            waits.truncate(1);
            writes.extend(waits);
        }
        for &(letter, tries, passes) in letters {
            writes.push(
                Insert::row(&LETTERS)
                    .value("grant_id", grant.as_str())
                    .value("learner_id", learner.as_str())
                    .value("grantee_sub", sub)
                    .value("guardian_sub", guardian.as_str())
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

/// The live grant `grant` of `row`, by `guardian`.
fn granted(row: RequestFields<'_>, grant: &str, guardian: &str, now: u64) -> Write {
    let notice = crate::guardians::consent::Notice::committed().map_or(0, |n| n.version);
    Insert::row(&GRANTS)
        .value("grant_id", grant)
        .value("learner_id", row.learner)
        .value("grantee_sub", row.grantee)
        .value("email", row.email)
        .value("kind", check::kind_name(row.kind))
        .value("scopes", check::kept(row.scopes))
        .value("approved_by", guardian)
        .value("approved_at", at(now))
        .value("expires_at", at(check::term(row.kind, now)))
        .value("notice", i64::from(notice))
        .into()
}
