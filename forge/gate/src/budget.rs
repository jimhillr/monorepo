//! The gate's write budget: its share of the 150 writes an hour (Jim,
//! 2026-11-28), and a full stop after any rate-limit answer.

pub const HOUR_MS: i64 = 3_600_000;

#[derive(Debug, PartialEq, Eq)]
pub enum Spend {
    Ok,
    OverBudget { used: u32, cap: u32 },
    Stopped(String),
}

pub fn check(used_last_hour: u32, cap: u32, stop: Option<&str>) -> Spend {
    if let Some(reason) = stop {
        return Spend::Stopped(reason.to_string());
    }
    if used_last_hour >= cap {
        return Spend::OverBudget {
            used: used_last_hour,
            cap,
        };
    }
    Spend::Ok
}

/// A host answer that means stop writing until a person clears it.
pub fn is_rate_limit(status: u16) -> bool {
    status == 429
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_at_the_cap_and_on_a_stop() {
        assert_eq!(check(19, 20, None), Spend::Ok);
        assert_eq!(check(20, 20, None), Spend::OverBudget { used: 20, cap: 20 });
        assert_eq!(check(0, 20, Some("429")), Spend::Stopped("429".into()));
        assert!(is_rate_limit(429));
        assert!(!is_rate_limit(403));
    }
}
