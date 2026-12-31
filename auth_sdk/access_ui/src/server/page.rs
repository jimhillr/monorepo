//! The page as the Worker answers it: every row and every line of the
//! history in plain words, with labels and level names instead of account
//! IDs and relations. An email shows only on a request still waiting (and
//! on people in an app that still keeps emails).

use std::collections::HashMap;

use auth_sdk_authz::access::{
    Access, AccessError, AccessStore, Appointment, BOOTSTRAP_REASON, EVERY_ADMIN, HistoryEntry,
    RECOVER_REASON,
};
use auth_sdk_authz::levels::{self, Level};

use crate::wire::{
    ADMIN, AccessPage, BREAK_GLASS_TEXT, GONE, HistoryLine, LevelView, PersonView, RequestView,
    first_admin_text, history_text, owner_admin_text,
};

fn person_view(row: &Appointment) -> PersonView {
    PersonView {
        sub: row.sub.clone(),
        label: row.label.clone(),
        // An app on its way to labels keeps both; the label is enough.
        email: row
            .email
            .clone()
            .filter(|_| row.label.as_deref().is_none_or(str::is_empty)),
        relation: row.relation.clone(),
        appointed_at: row.appointed_at,
    }
}

/// What the pages call each of `people`, by account ID.
pub(super) fn called<S: AccessStore>(
    access: &Access<S>,
    people: &[Appointment],
) -> HashMap<String, String> {
    let levels = level_views(access);
    let name = |row: &Appointment| {
        let level = levels.iter().find(|l| l.relation == row.relation);
        person_view(row).who(level.map_or(&row.relation, |l| &l.name))
    };
    people.iter().map(|p| (p.sub.clone(), name(p))).collect()
}

/// Words the history from what the app knows about people now.
struct Words<'a, S> {
    access: &'a Access<S>,
    levels: &'a [LevelView],
    called: HashMap<String, String>,
}

impl<'a, S: AccessStore> Words<'a, S> {
    fn new(access: &'a Access<S>, levels: &'a [LevelView], people: &[Appointment]) -> Self {
        Self {
            access,
            levels,
            called: called(access, people),
        }
    }

    fn person(&self, sub: &str) -> &str {
        if self.access.is_sealed_admin(sub) {
            ADMIN
        } else {
            self.called.get(sub).map_or(GONE, String::as_str)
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
    let words = Words::new(access, &levels, &people);

    Ok(AccessPage {
        requests: requests
            .iter()
            .map(|r| RequestView {
                sub: r.sub.clone(),
                name: r.name.clone(),
                email: r.email.clone(),
                requested_at: r.requested_at,
                note: String::new(),
            })
            .collect(),
        people: people.iter().map(person_view).collect(),
        history: history.iter().rev().map(|e| words.line(e)).collect(),
        admins_in_app: access.admins_in_app(),
        labels: access.keeps_labels(),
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
    let people = access.appointments(actor).await?;
    let levels = level_views(access);
    let words = Words::new(access, &levels, &people);
    Ok(changes.iter().map(|e| words.line(e)).collect())
}
