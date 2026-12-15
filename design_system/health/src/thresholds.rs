//! The money and capacity thresholds (decision 0004 point 1, DEG-107).

use crate::Level;

/// Money for fewer months than this is `watch`; the ledger's
/// `low_months` in `standards/money/runway.toml` overrides it.
pub const DEFAULT_LOW_MONTHS: f64 = 3.0;

/// Money for fewer months than this is `critical`.
pub const CRITICAL_MONTHS: f64 = 1.0;

/// A capacity meter projected to this share of its limit (or more) by the
/// end of its window is `watch`, which starts conserve mode early enough
/// that no product meets a vendor cap first (DEG-107).
pub const WATCH_PCT: f64 = 70.0;

/// A capacity meter projected to this share (or more) is `critical`.
pub const CRITICAL_PCT: f64 = 90.0;

/// The ledger's runway status, from `runway.json` (cost `money.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MoneyStatus {
    /// The burn is zero or less, or money covers `low_months` of burn.
    Funded,
    /// Money for under `low_months` of burn.
    Low,
    /// More owed than held. Money owed to Jim counts toward `out` (Jim,
    /// 2026-12-13: only money in hand counts).
    Out,
    /// Missing, or a status this version doesn't know.
    #[default]
    Unknown,
}

impl MoneyStatus {
    /// The status's name in `runway.json`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Funded => "funded",
            Self::Low => "low",
            Self::Out => "out",
            Self::Unknown => "unknown",
        }
    }

    /// Reads a status; anything it doesn't know reads as `Unknown`.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        match text.trim() {
            "funded" => Self::Funded,
            "low" => Self::Low,
            "out" => Self::Out,
            _ => Self::Unknown,
        }
    }
}

/// The suite's money level from the ledger's runway.
///
/// `months` is `None` when the ledger has no burn to divide by. `out` is
/// always `critical`; otherwise the months decide: under
/// [`CRITICAL_MONTHS`] is `critical`, under `low_months` is `watch`, the
/// rest `good`. Without months, `funded` is `good`, `low` is `watch`.
#[must_use]
pub fn money_level(status: MoneyStatus, months: Option<f64>, low_months: f64) -> Level {
    let low_months = if low_months.is_finite() && low_months > CRITICAL_MONTHS {
        low_months
    } else {
        DEFAULT_LOW_MONTHS
    };
    match (status, months) {
        (MoneyStatus::Out, _) => Level::Critical,
        (MoneyStatus::Unknown, _) => Level::Unknown,
        (_, Some(m)) if m.is_nan() => Level::Unknown,
        (_, Some(m)) if m < CRITICAL_MONTHS => Level::Critical,
        (_, Some(m)) if m < low_months => Level::Watch,
        (_, Some(_)) | (MoneyStatus::Funded, None) => Level::Good,
        (MoneyStatus::Low, None) => Level::Watch,
    }
}

/// One capacity meter's level from its share used, projected to the end
/// of its window at today's pace (0 to 100, or more once over).
///
/// A hit cap is `critical` whatever the share says.
#[must_use]
pub fn capacity_level(projected_pct: f64, cap_hit: bool) -> Level {
    if cap_hit {
        Level::Critical
    } else if projected_pct.is_nan() {
        Level::Unknown
    } else if projected_pct >= CRITICAL_PCT {
        Level::Critical
    } else if projected_pct >= WATCH_PCT {
        Level::Watch
    } else {
        Level::Good
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CRITICAL_PCT, DEFAULT_LOW_MONTHS, Level, MoneyStatus, WATCH_PCT, capacity_level,
        money_level,
    };

    #[test]
    fn out_is_always_critical() {
        assert_eq!(money_level(MoneyStatus::Out, None, 3.0), Level::Critical);
        assert_eq!(
            money_level(MoneyStatus::Out, Some(0.0), 3.0),
            Level::Critical
        );
        assert_eq!(
            money_level(MoneyStatus::Out, Some(24.0), 3.0),
            Level::Critical
        );
    }

    #[test]
    fn months_edges() {
        let level = |m| money_level(MoneyStatus::Funded, Some(m), DEFAULT_LOW_MONTHS);
        assert_eq!(level(0.0), Level::Critical);
        assert_eq!(level(0.9), Level::Critical);
        assert_eq!(level(1.0), Level::Watch);
        assert_eq!(level(2.9), Level::Watch);
        assert_eq!(level(3.0), Level::Good);
        assert_eq!(level(-2.0), Level::Critical);
        assert_eq!(level(f64::INFINITY), Level::Good);
        assert_eq!(level(f64::NAN), Level::Unknown);
    }

    #[test]
    fn low_months_comes_from_the_ledger() {
        assert_eq!(money_level(MoneyStatus::Low, Some(4.0), 6.0), Level::Watch);
        assert_eq!(
            money_level(MoneyStatus::Funded, Some(6.0), 6.0),
            Level::Good
        );
        // A nonsense low_months falls back to the default of 3.
        assert_eq!(money_level(MoneyStatus::Low, Some(2.0), 0.5), Level::Watch);
        assert_eq!(
            money_level(MoneyStatus::Low, Some(3.0), f64::NAN),
            Level::Good
        );
    }

    #[test]
    fn without_months_the_status_decides() {
        assert_eq!(money_level(MoneyStatus::Funded, None, 3.0), Level::Good);
        assert_eq!(money_level(MoneyStatus::Low, None, 3.0), Level::Watch);
        assert_eq!(money_level(MoneyStatus::Unknown, None, 3.0), Level::Unknown);
        assert_eq!(
            money_level(MoneyStatus::Unknown, Some(9.0), 3.0),
            Level::Unknown
        );
    }

    #[test]
    fn money_status_names_round_trip() {
        for s in [MoneyStatus::Funded, MoneyStatus::Low, MoneyStatus::Out] {
            assert_eq!(MoneyStatus::parse(s.as_str()), s);
        }
        assert_eq!(MoneyStatus::parse("broke"), MoneyStatus::Unknown);
    }

    #[test]
    fn capacity_edges() {
        assert_eq!(capacity_level(0.0, false), Level::Good);
        assert_eq!(capacity_level(69.9, false), Level::Good);
        assert_eq!(capacity_level(WATCH_PCT, false), Level::Watch);
        assert_eq!(capacity_level(89.9, false), Level::Watch);
        assert_eq!(capacity_level(CRITICAL_PCT, false), Level::Critical);
        assert_eq!(capacity_level(250.0, false), Level::Critical);
        assert_eq!(capacity_level(f64::NAN, false), Level::Unknown);
    }

    #[test]
    fn a_hit_cap_is_critical() {
        assert_eq!(capacity_level(5.0, true), Level::Critical);
        assert_eq!(capacity_level(f64::NAN, true), Level::Critical);
    }
}
