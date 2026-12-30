//! Who became or stopped being an admin in the last 14 days, above every
//! admin page, so nobody is made an admin quietly (`auth_sdk` decision 0006
//! item 2). The lines come with the account (`GET /api/me`).

use auth_sdk_access_ui::ui::AdminChangesNotice;
use dioxus::prelude::*;

use crate::components::learner_session::SessionState;

/// The notice for the signed-in admin; nothing when the admins are the same.
#[component]
pub fn AdminChanges() -> Element {
    let changes = try_use_context::<SessionState>()
        .and_then(|s| {
            let account = s.account.read();
            account.as_ref().map(|a| a.waiting.admin_changes.clone())
        })
        .unwrap_or_default();
    rsx! { AdminChangesNotice { changes } }
}
