//! Your account (risk decision 0004): **Save a copy of everything**, for
//! every adult (PRIV-205); **Delete my account**, which deletes
//! the jimhillr account everywhere with 90 days to undo it, and **Delete
//! only my Blue Eel data**, which keeps the account for the other apps.
//! Both screens of the first are `auth_sdk`'s; this file says what Blue
//! Eel adds, and shows a deleted account only **Keep my account**.

use crate::Route;
use crate::account::{Account, Role};
use crate::components::learner_session::{SessionState, read_account, sign_in as start_sign_in};
use crate::components::save_copy::SaveCopy;
use crate::forget;
use crate::guardian_mode::wire::{GUARDIAN_PATH, GuardianAction, GuardianPage};
use crate::learner_session::{Answer, Phase, call_path_js, sign_out_js};
use crate::schools;
use auth_sdk_access_ui::ui::{AccountGate, DeleteAccount, SignIn};
use dioxus::document::eval;
use dioxus::prelude::*;

/// What goes at once on Blue Eel whichever way an account is deleted,
/// because it is a child's (PRIV-305), so Keep my account can't bring it
/// back. The Worker does it: `blue_eel_manage_worker/src/closing.rs`.
pub const AT_ONCE: &str = "On Blue Eel some things are erased straight away, and keeping your \
    account doesn't bring them back: each learner only you look after, every share of a learner \
    you approved or were given, and a school only you teach at, with its learners no guardian \
    has claimed. A learner with another guardian stays with them.";

/// The IDs of the learners that go with the account, whose practice this
/// tablet clears. Each half is `None` until the Worker says, and empty for
/// a role the account doesn't hold.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Clearing {
    /// A guardian's own learners.
    family: Option<Vec<String>>,
    /// The learners of the schools only this teacher teaches at.
    class: Option<Vec<String>>,
}

impl Clearing {
    /// Before anything is read.
    fn unread(guardian: bool, educator: bool) -> Self {
        Self {
            family: (!guardian).then(Vec::new),
            class: (!educator).then(Vec::new),
        }
    }

    fn ids(&self) -> Vec<String> {
        [&self.family, &self.class]
            .into_iter()
            .flatten()
            .flatten()
            .cloned()
            .collect()
    }
}

/// Reads into `clearing` which learners go with the account of the adult
/// with `token`. It keeps what an earlier read said when this one fails.
async fn read_clearing(
    mut clearing: Signal<Clearing>,
    token: &str,
    guardian: bool,
    educator: bool,
) {
    if guardian && let Some(ids) = learners_to_clear(token).await {
        clearing.write().family = Some(ids);
    }
    if educator && let Some(ids) = schools::learners_to_clear(token).await {
        clearing.write().class = Some(ids);
    }
}

/// What a guardian or teacher reads on both confirm screens about the
/// practice their learners left in browsers, which the Worker can't reach.
/// A teacher whose account takes no learner with it reads nothing.
///
/// Opening it reads the learners again, because a guardian may have claimed
/// one, or another teacher joined the school, since the page opened.
#[component]
fn TabletWords(
    token: String,
    guardian: bool,
    educator: bool,
    clearing: Signal<Clearing>,
) -> Element {
    use_future(move || {
        let token = token.clone();
        async move { read_clearing(clearing, &token, guardian, educator).await }
    });
    let Clearing { family, class } = clearing();
    let class_unread = class.is_none();
    let class_goes = class.as_ref().is_none_or(|ids| !ids.is_empty());
    if !guardian && !class_goes {
        return rsx! {};
    }
    let page = match (guardian, class_goes) {
        (true, true) => "Data or My class",
        (true, false) => "Data",
        (false, _) => "My class",
    };
    rsx! {
        p {
            if (guardian && family.is_some()) || class.is_some_and(|ids| !ids.is_empty()) {
                "The practice of each learner this deletes goes from this tablet too. "
            }
            if family.is_none() {
                "Blue Eel couldn't read your learners, so their practice may stay on this tablet: clear each one on Data first. "
            }
            if class_unread {
                "Blue Eel couldn't read your classes, so their learners' practice may stay on this tablet: clear each one on My class first. "
            }
            "Another tablet keeps its copy. To remove it there, first open {page} on that tablet and press Clear from this tablet for each learner."
        }
    }
}

/// The IDs of the learners that go with the account of the guardian with
/// `token`, or `None` when the Worker didn't say.
async fn learners_to_clear(token: &str) -> Option<Vec<String>> {
    let answer = Answer::parse(
        &eval(&call_path_js(GUARDIAN_PATH, token, None))
            .join::<String>()
            .await
            .unwrap_or_default(),
    );
    crate::guardian_mode::read_as::<GuardianPage>(answer.status, &answer.body)
        .ok()
        .map(|page| forget::deleted_with_account(&page.learners))
}

/// The confirm screens' offer to save a copy before anything goes.
const COPY_FIRST: &str = "Save a copy first";

/// Saving a copy and the two ways to delete, for the signed-in `account`.
#[component]
pub fn AccountCards(account: Account) -> Element {
    let state = use_context::<SessionState>();
    let sign_in = account.sign_in();
    let guardian = account.holds(Role::Guardian);
    let educator = account.holds(Role::Educator);
    let token = account.token.0.clone();
    let email = account.email.clone();
    let closed = sign_in.clone();
    let experts = try_use_context::<crate::experts::ExpertState>();
    // Read before anything is deleted: afterwards the Worker can't say.
    let clearing = use_signal(|| Clearing::unread(guardian, educator));
    let reading = account.persona.is_none().then(|| token.clone());
    use_future(move || {
        let token = reading.clone();
        async move {
            if let Some(token) = token {
                read_clearing(clearing, &token, guardian, educator).await;
            }
        }
    });
    // From here on the app shows this account only Keep my account.
    let on_done = move |_| {
        let mut state = state;
        // Before the phase changes, which takes this page away.
        if let Some(js) = forget::deleted_js(&clearing.peek().ids(), &(state.phase)()) {
            eval(&js);
        }
        if let Some(mut experts) = experts {
            experts.access.set(None);
        }
        state.phase.set(Phase::Off);
        state.account.set(None);
        state.closed.set(Some(closed.clone()));
    };
    if let Some(persona) = &account.persona {
        return rsx! {
            p { "You are using Blue Eel as {persona.name}. Stop the persona to delete your own account." }
        };
    }
    rsx! {
        if let Some(email) = email {
            p { style: "margin: 0;", "Signed in as {email}." }
        }
        section { class: "account-card", "aria-labelledby": "save-a-copy",
            h2 { id: "save-a-copy", "Save a copy of your data" }
            p {
                "One zip file with everything Blue Eel keeps about you"
                if guardian {
                    " and each learner you look after"
                }
                ". Practice kept only on a tablet isn't in it."
            }
            SaveCopy { token: token.clone(), label: "Save a copy of everything" }
        }
        section { class: "account-card", "aria-labelledby": "delete-account",
            h2 { id: "delete-account", "Delete your account" }
            p { "Your jimhillr account signs you in to Blue Eel and our other apps. Delete it and it is gone from all of them. You have 90 days to change your mind." }
            DeleteAccount {
                app: "Blue Eel",
                sign_in,
                on_sign_in_again: move |()| start_sign_in(state.problem, &Route::YourAccount {}.to_string()),
                on_done,
                SaveCopy { token: token.clone(), label: COPY_FIRST }
                p { {AT_ONCE} }
                TabletWords { token: token.clone(), guardian, educator, clearing }
            }
        }
        section { class: "account-card", "aria-labelledby": "delete-blue-eel-data",
            h2 { id: "delete-blue-eel-data", "Delete only what Blue Eel keeps" }
            p { "Your learners, programs, shares, notes and roles on Blue Eel go. Your jimhillr account stays for our other apps, and you can start on Blue Eel again." }
            OnlyBlueEel { token, guardian, educator, clearing }
        }
    }
}

/// The button that deletes only what Blue Eel keeps (PRIV-203), at once.
#[component]
fn OnlyBlueEel(
    token: String,
    guardian: bool,
    educator: bool,
    clearing: Signal<Clearing>,
) -> Element {
    let mut asking = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut failed = use_signal(|| None::<String>);
    let deleting = token.clone();
    let on_delete = move |_| {
        let token = deleting.clone();
        // Now, because a read that ends after the delete finds nobody.
        let ids = clearing.peek().ids();
        spawn(async move {
            busy.set(true);
            let body = serde_json::to_string(&GuardianAction::DeleteAccount).unwrap_or_default();
            let answer = Answer::parse(
                &eval(&call_path_js(GUARDIAN_PATH, &token, Some(&body)))
                    .join::<String>()
                    .await
                    .unwrap_or_default(),
            );
            match crate::guardian_mode::read_as::<GuardianPage>(answer.status, &answer.body) {
                // Every role and learner this page load knew is gone.
                Ok(_) => {
                    // Signing out forgets any running session.
                    if let Some(js) = forget::deleted_js(&ids, &Phase::Off) {
                        let _ = eval(&js).join::<String>().await;
                    }
                    let _ = eval(&sign_out_js()).join::<String>().await;
                }
                Err(words) => failed.set(Some(words)),
            }
            busy.set(false);
        });
    };
    rsx! {
        section { class: "access access-account", aria_busy: if busy() { "true" } else { "false" },
            if let Some(words) = failed() {
                p { class: "access-notice access-failed", role: "alert", "{words}" }
            }
            if asking() {
                SaveCopy { token: token.clone(), label: COPY_FIRST }
                p { role: "alert",
                    "Delete everything Blue Eel keeps about you now? You can't undo this. Each learner only you look after is deleted"
                    if educator {
                        ", and so is a school only you teach at, with its learners no guardian has claimed"
                    }
                    ". A learner with another guardian stays with them. You are signed out."
                }
                TabletWords { token: token.clone(), guardian, educator, clearing }
                div { class: "access-choices",
                    button { r#type: "button", class: "access-remove", disabled: busy(), onclick: on_delete, "Yes, delete my Blue Eel data" }
                    button { r#type: "button", disabled: busy(), onclick: move |_| asking.set(false), "Cancel" }
                }
            } else {
                button { r#type: "button", class: "access-remove", onclick: move |_| asking.set(true), "Delete only my Blue Eel data" }
            }
        }
    }
}

/// All the app shows an account its owner deleted: Keep my account or
/// Erase now instead, and Sign out. Once kept, it opens as after a sign-in.
#[component]
pub fn ClosedAccount(sign_in: SignIn) -> Element {
    let state = use_context::<SessionState>();
    let tokens = (sign_in.access_token.clone(), sign_in.id_token.clone());
    rsx! {
        div { class: "your-account", style: "max-width: 560px; margin: 0 auto;",
            AccountGate {
                sign_in,
                on_sign_in_again: move |()| start_sign_in(state.problem, "/"),
                Reopen { access_token: tokens.0, id_token: tokens.1 }
            }
            div { class: "access access-account",
                button {
                    r#type: "button",
                    onclick: move |_| {
                        spawn(async {
                            let _ = eval(&sign_out_js()).join::<String>().await;
                        });
                    },
                    "Sign out"
                }
            }
        }
    }
}

/// Opens the account that was just kept.
#[component]
fn Reopen(access_token: String, id_token: Option<String>) -> Element {
    let state = use_context::<SessionState>();
    let experts = try_use_context::<crate::experts::ExpertState>();
    let router = try_use_context::<dioxus::router::RouterContext>();
    let nav = router.as_ref().map(|_| navigator());
    use_future(move || {
        let tokens = (access_token.clone(), id_token.clone());
        async move { read_account(state, experts, nav, tokens, None).await }
    });
    rsx! { p { role: "status", "Opening your account…" } }
}
