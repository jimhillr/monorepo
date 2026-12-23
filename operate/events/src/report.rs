//! What the hub says about itself: `reports/event-hub.json` beside the job
//! engine's reports, and the `health` RPC answer. Its alerts carry
//! `operate/...` keys for operate's alert rules to page on (operate
//! decision 0002); the names in it come from the repo and the reasons are
//! fixed text, so nothing in it was typed by a stranger.

use events_envelope::Time;
use serde::Serialize;

/// One subscription.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Standing {
    pub subscription: String,
    /// False for one that only reads the log itself.
    pub pushed: bool,
    pub place: i64,
    /// Events it wants that it isn't done with.
    pub waiting: i64,
    pub failed_tries: i64,
    /// Unix seconds.
    pub failing_since: Option<i64>,
    pub parked: bool,
    pub why: Option<String>,
    pub missed: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Alert {
    /// Which subscription and what is wrong, the same until it is fixed.
    pub key: String,
    pub what: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    pub version: u32,
    pub taken_at: Time,
    pub head: i64,
    pub alerts: Vec<Alert>,
    pub subscriptions: Vec<Standing>,
}

impl Report {
    #[must_use]
    pub fn new(now: i64, head: i64, subscriptions: Vec<Standing>) -> Self {
        let mut alerts = Vec::new();
        for s in &subscriptions {
            let name = &s.subscription;
            if s.parked {
                let why = s.why.as_deref().unwrap_or("it stopped answering");
                alerts.push(Alert {
                    key: format!("operate/event-hub/parked/{name}"),
                    what: format!("the event hub parked {name}: {why}"),
                });
            }
            if s.missed > 0 {
                alerts.push(Alert {
                    key: format!("operate/event-hub/missed/{name}"),
                    what: format!("{name} missed events that left the log after 7 days"),
                });
            }
        }
        Self {
            version: 1,
            taken_at: Time::from_unix(u64::try_from(now).unwrap_or(0)),
            head,
            alerts,
            subscriptions,
        }
    }
}
