//! When to try a failed delivery again: growing waits for a day, then the
//! subscription is parked. Parked, the hub alerts and asks only now and
//! then; the subscription keeps its place, so once it answers it gets
//! everything it missed that is still in the log.

/// The wait after the first failure, the second, and so on, in seconds;
/// the last one repeats.
const WAITS: [i64; 8] = [10, 60, 300, 900, 1800, 3600, 7200, 14_400];
/// Failing this long parks a subscription.
pub const GIVE_UP: i64 = 24 * 3600;
/// How often a parked subscription is asked again. Also the longest a
/// `Retry-After` can make the hub wait.
pub const PROBE: i64 = 6 * 3600;

/// How a delivery ended. Holds nothing a subscriber wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Any 2xx answer.
    Delivered,
    /// Another answer, and the seconds in its `Retry-After`.
    Refused {
        status: u16,
        retry_after: Option<i64>,
    },
    /// No answer in time.
    Timeout,
    /// The call itself failed.
    Unreachable,
    /// The hub has no secret of that name, or it isn't one: nothing was
    /// sent, because nothing goes out unsigned.
    NoSecret,
    /// The hub has no service binding of that name.
    NoBinding,
}

impl Outcome {
    /// Why it failed, for the report.
    #[must_use]
    pub fn why(self) -> String {
        match self {
            Self::Delivered => "delivered".into(),
            Self::Refused { status, .. } => format!("answered {status}"),
            Self::Timeout => "no answer in time".into(),
            Self::Unreachable => "could not be reached".into(),
            Self::NoSecret => "its signing secret is missing or malformed on the hub".into(),
            Self::NoBinding => "its service binding is missing on the hub".into(),
        }
    }
}

/// What to do after a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Next {
    pub at: i64,
    pub parked: bool,
}

/// What to do after failure number `tries` (from 1) of a delivery that has
/// been failing since `since`. A 410 parks at once: Standard Webhooks has a
/// subscriber answer that when it wants no more.
#[must_use]
pub fn after(outcome: Outcome, tries: i64, since: i64, now: i64) -> Next {
    let gone = matches!(outcome, Outcome::Refused { status: 410, .. });
    if gone || now.saturating_sub(since) >= GIVE_UP {
        return Next {
            at: now + PROBE,
            parked: true,
        };
    }
    let step = usize::try_from(tries.saturating_sub(1)).unwrap_or(0);
    let wait = WAITS[step.min(WAITS.len() - 1)];
    let asked = match outcome {
        Outcome::Refused {
            retry_after: Some(s),
            ..
        } => s.min(PROBE),
        _ => 0,
    };
    Next {
        at: now + wait.max(asked),
        parked: false,
    }
}
