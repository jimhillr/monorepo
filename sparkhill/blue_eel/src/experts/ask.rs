//! The expert's first run (sparkhill decision 0008 item 7). **Ask to
//! join** says Blue Eel appoints its experts and takes a short note; the
//! same page then shows **Waiting**, **Approved** or **Not this time** at
//! each sign-in. Once appointed, the next sign-in shows the expert
//! agreement before anything else, then **Learners shared with me**. The
//! admin reads each note beside the request on **Experts**, the admin's
//! home, which lists who is waiting first.
//!
//! The Worker (`src/asks.rs`) decides every state; these pages only show
//! what it answered. The views only render what they are given, so the
//! SSR tests check them natively.

#[cfg(test)]
mod tests;
mod view;
pub mod wire;

pub use view::{AgreementFirst, AskToJoin};

/// What each state is called, as the page's status says it.
#[must_use]
pub fn status(request: &wire::MyRequest) -> Option<&'static str> {
    match request {
        wire::MyRequest::None => None,
        wire::MyRequest::Waiting { .. } => Some("Waiting"),
        wire::MyRequest::Approved { .. } => Some("Approved"),
        wire::MyRequest::Declined { .. } => Some("Not this time"),
    }
}
