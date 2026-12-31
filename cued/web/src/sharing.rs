//! Whether the person shares with a partner, and how many suggestions wait
//! for them: every page's header shows it (CUED-012).

use cued_wire::Sharing;
use dioxus::prelude::*;

use crate::api::{Failed, use_api};

#[derive(Clone, Copy, PartialEq)]
pub struct Ours {
    /// `None` until the Worker has answered.
    pub now: ReadSignal<Option<Result<Sharing, Failed>>>,
    pub refresh: Callback<()>,
}

impl Ours {
    /// Suggestions waiting, as far as is known.
    pub fn waiting(self) -> usize {
        match &*self.now.read() {
            Some(Ok(sharing)) => sharing.waiting,
            _ => 0,
        }
    }

    pub fn has_partner(self) -> bool {
        matches!(&*self.now.read(), Some(Ok(sharing)) if sharing.since.is_some())
    }
}

pub fn use_ours() -> Ours {
    use_context()
}

/// Gives every page [`Ours`], asked for again whenever a signal `when` reads
/// changes: the page they are on.
pub fn provide(when: impl Fn() + 'static) {
    let api = use_api();
    let mut now = use_resource(move || {
        when();
        async move { api.get::<Sharing>("/api/partner").await }
    });
    let refresh = use_callback(move |()| now.restart());
    use_context_provider(|| Ours {
        now: now.value(),
        refresh,
    });
}
