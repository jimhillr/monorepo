//! The page as the Worker answers it: every row and every line of the
//! history in plain words, with emails and level names instead of account
//! IDs and relations.

use std::collections::HashMap;

use auth_sdk_authz::access::{
    Access, AccessError, AccessRequest, AccessStore, Appointment, BOOTSTRAP_REASON, EVERY_ADMIN,
    HistoryEntry, RECOVER_REASON,
};
use auth_sdk_authz::levels::{self, Level};

use crate::wire::{
    ADMIN, AccessPage, BREAK_GLASS_TEXT, GONE, HistoryLine, LevelView, NO_EMAIL_YET, PersonView,
    RequestView, first_admin_text, history_text, owner_admin_text,
};

/// A row's email, or words for a row that has none yet.
pub(super) fn shown_email(email: &str) -> String {
    if email.is_empty() {
        NO_EMAIL_YET.to_owned()
    } else {
        email.to_owned()
    }
}

/// Words the history from what the app knows about people now.
struct Words<'a, S> {
    access: &'a Access<S>,
    levels: &'a [LevelView],
    emails: HashMap<&'a str, String>,
}

impl<'a, S: AccessStore> Words<'a, S> {
    fn new(
        access: &'a Access<S>,
        levels: &'a [LevelView],
        people: &'a [Appointment],
        requests: &'a [AccessRequest],
    ) -> Self {
        let people = people.iter().map(|p| (p.sub.as_str(), &p.email));
        let requests = requests.iter().map(|r| (r.sub.as_str(), &r.email));
        Self {
            access,
            levels,
            emails: people
                .chain(requests)
                .map(|(sub, email)| (sub, shown_email(email)))
                .collect(),
        }
    }

    fn person(&self, sub: &str) -> &str {
        if self.access.is_sealed_admin(sub) {
            ADMIN
        } else {
            self.emails.get(sub).map_or(GONE, String::as_str)
        }
    }

    fn level<'b>(&'b self, relation: Option<&'b String>) -> Option<&'b str> {
        let relation = relation?;
        let level = self.levels.iter().find(|l| &l.relation == relation);
        Some(level.map_or(relation, |l| &l.name))
    }

    fn line(&self, entry: &HistoryEntry) -> HistoryLine {
        let person = self.person(&entry.sub);
        let text = if entry.sub == EVERY_ADMIN {
            BREAK_GLASS_TEXT.to_owned()
        } else if entry.reason == BOOTSTRAP_REASON && entry.changes_an_admin() {
            first_admin_text(person)
        } else if entry.reason == RECOVER_REASON && entry.changes_an_admin() {
            owner_admin_text(person)
        } else {
            history_text(
                self.person(&entry.actor_sub),
                person,
                self.level(entry.level_before.as_ref()),
                self.level(entry.level_after.as_ref()),
            )
        };
        HistoryLine {
            id: entry.id,
            at: entry.at,
            text,
        }
    }
}

fn level_views<S: AccessStore>(access: &Access<S>) -> Vec<LevelView> {
    let view = |l: &Level| LevelView {
        relation: l.relation.clone(),
        name: l.name.clone(),
        description: l.description.clone(),
    };
    let admin = access.admins_in_app().then(|| view(&levels::admin()));
    admin
        .into_iter()
        .chain(access.levels().appointable().iter().map(view))
        .collect()
}

/// The whole page for `actor`.
pub(super) async fn page<S: AccessStore>(
    access: &Access<S>,
    actor: &str,
    now: u64,
) -> Result<AccessPage, AccessError> {
    access.prune_requests(now).await?;
    let requests = access.requests(actor).await?;
    let people = access.appointments(actor).await?;
    let history = access.history(actor).await?;
    let admin_changes = access.admin_changes(actor, now).await?;
    let levels = level_views(access);
    let words = Words::new(access, &levels, &people, &requests);

    Ok(AccessPage {
        requests: requests
            .iter()
            .map(|r| RequestView {
                sub: r.sub.clone(),
                email: r.email.clone(),
                requested_at: r.requested_at,
                note: String::new(),
            })
            .collect(),
        people: people
            .iter()
            .map(|p| PersonView {
                sub: p.sub.clone(),
                email: shown_email(&p.email),
                relation: p.relation.clone(),
                appointed_at: p.appointed_at,
            })
            .collect(),
        history: history.iter().rev().map(|e| words.line(e)).collect(),
        admins_in_app: access.admins_in_app(),
        admin_changes: admin_changes.iter().map(|e| words.line(e)).collect(),
        no_longer_admin: false,
        levels,
    })
}

/// The recent changes to who is an admin, worded like the history.
pub(super) async fn admin_changes<S: AccessStore>(
    access: &Access<S>,
    actor: &str,
    now: u64,
) -> Result<Vec<HistoryLine>, AccessError> {
    let changes = access.admin_changes(actor, now).await?;
    if changes.is_empty() {
        return Ok(Vec::new());
    }
    let requests = access.requests(actor).await?;
    let people = access.appointments(actor).await?;
    let levels = level_views(access);
    let words = Words::new(access, &levels, &people, &requests);
    Ok(changes.iter().map(|e| words.line(e)).collect())
}
