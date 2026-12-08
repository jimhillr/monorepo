//! Six-day weekly credit pacing math (`genai decision 0001`), conservative
//! fallback capacity, and RFC 3339 UTC timestamp parsing.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Default per-thread weekly credit burn rate per hour (`genai decision 0001`).
pub const DEFAULT_T7: f64 = 0.0015;
/// Hard cap on concurrent forge-writing threads (`standards/reviewers.toml`).
pub const FORGE_WRITER_CAP: usize = 5;
/// Hard cap on `run-an-actor` overflow threads per cycle (`genai decision 0001`).
pub const ACTOR_OVERFLOW_CAP: usize = 4;
/// Five-hour utilization threshold that triggers `HOLD_5H`.
pub const FIVE_HOUR_HOLD_THRESHOLD: f64 = 0.90;
/// Maximum new threads started in a single metered burst.
pub const MAX_BURST_THREADS: usize = 8;

/// Quota status reported by a rolling usage window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowStatus {
    Allowed,
    AllowedWarning,
    Rejected,
}

/// Pacing verdict returned by [`evaluate_pacing`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PacingStatus {
    #[serde(rename = "STOP")]
    Stop,
    #[serde(rename = "HOLD_5H")]
    Hold5h,
    #[serde(rename = "AHEAD")]
    Ahead,
    #[serde(rename = "BEHIND")]
    Behind,
}

/// Which capacity policy was applied during bootstrap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PacingMode {
    SixDayPacing,
    Conservative,
}

/// Inputs to the six-day weekly credit pacing calculation.
#[derive(Debug, Clone, PartialEq)]
pub struct PacingInput {
    pub u7: f64,
    pub days_to_reset: f64,
    pub u5: Option<f64>,
    pub five_hour_status: WindowStatus,
    pub seven_day_status: WindowStatus,
    pub is_using_overage: bool,
    pub working: usize,
    pub t7: f64,
    pub active_forge_writers: usize,
    pub forge_writer_cap: usize,
    pub actor_overflow_cap: usize,
}

/// Computed pacing decision and worker split.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PacingDecision {
    pub status: PacingStatus,
    pub target_line: f64,
    pub gap: f64,
    pub w_star: usize,
    pub total_to_start: usize,
    pub pr_workers: usize,
    pub actor_workers: usize,
    pub reason: String,
}

/// Error returned when pacing inputs or timestamps are invalid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PacingError(String);

impl PacingError {
    fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for PacingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for PacingError {}

/// Evaluate the six-day weekly credit pacing rule (`genai decision 0001`).
///
/// # Errors
///
/// Returns `PacingError` if `u7`, `u5`, `days_to_reset`, or `t7` are non-finite
/// or outside their valid bounds.
pub fn evaluate_pacing(input: &PacingInput) -> Result<PacingDecision, PacingError> {
    validate_input(input)?;
    let target_line = ((7.0 - input.days_to_reset) / 6.0).clamp(0.0, 1.0);
    let gap = target_line - input.u7;

    if input.is_using_overage || input.seven_day_status == WindowStatus::Rejected {
        return Ok(stopped_decision(
            PacingStatus::Stop,
            target_line,
            gap,
            "overage active or seven-day window rejected; start 0 threads and alert Jim",
        ));
    }

    let five_hour_high = input.u5.is_some_and(|u| u >= FIVE_HOUR_HOLD_THRESHOLD);
    if input.five_hour_status == WindowStatus::Rejected || five_hour_high {
        return Ok(stopped_decision(
            PacingStatus::Hold5h,
            target_line,
            gap,
            "five-hour window rejected or >= 90%; hold until five-hour reset",
        ));
    }

    if gap < 0.0 {
        return Ok(stopped_decision(
            PacingStatus::Ahead,
            target_line,
            gap,
            format!(
                "ahead of 6-day pace line ({:.1}% vs {:.1}%)",
                input.u7 * 100.0,
                target_line * 100.0
            ),
        ));
    }

    Ok(compute_behind_decision(input, target_line, gap))
}

fn validate_input(input: &PacingInput) -> Result<(), PacingError> {
    if !input.u7.is_finite() || !(0.0..=1.0).contains(&input.u7) {
        return Err(PacingError::new(format!(
            "u7 ({}) must be finite and within 0.0..=1.0",
            input.u7
        )));
    }
    if !input.days_to_reset.is_finite() || !(0.0..=7.0).contains(&input.days_to_reset) {
        return Err(PacingError::new(format!(
            "days_to_reset ({}) must be finite and within 0.0..=7.0",
            input.days_to_reset
        )));
    }
    if let Some(u5) = input.u5
        && (!u5.is_finite() || !(0.0..=1.0).contains(&u5))
    {
        return Err(PacingError::new(format!(
            "u5 ({u5}) must be finite and within 0.0..=1.0"
        )));
    }
    if !input.t7.is_finite() || input.t7 <= 0.0 {
        return Err(PacingError::new(format!(
            "t7 ({}) must be finite and > 0.0",
            input.t7
        )));
    }
    Ok(())
}

fn stopped_decision(
    status: PacingStatus,
    target_line: f64,
    gap: f64,
    reason: impl Into<String>,
) -> PacingDecision {
    PacingDecision {
        status,
        target_line,
        gap,
        w_star: 0,
        total_to_start: 0,
        pr_workers: 0,
        actor_workers: 0,
        reason: reason.into(),
    }
}

fn compute_behind_decision(input: &PacingInput, target_line: f64, gap: f64) -> PacingDecision {
    let raw_w_star = ((1.0 / 144.0) + (gap / 12.0)) / input.t7;
    let w_star = ceil_to_usize(raw_w_star);
    let desired_working = w_star.max(5);
    let total_to_start = desired_working
        .saturating_sub(input.working)
        .min(MAX_BURST_THREADS);
    let forge_slots = input
        .forge_writer_cap
        .saturating_sub(input.active_forge_writers);
    let pr_workers = total_to_start.min(forge_slots);
    let remaining = total_to_start.saturating_sub(pr_workers);
    let actor_workers = if gap > 0.0 {
        remaining.min(input.actor_overflow_cap)
    } else {
        0
    };

    PacingDecision {
        status: PacingStatus::Behind,
        target_line,
        gap,
        w_star,
        total_to_start,
        pr_workers,
        actor_workers,
        reason: format!(
            "behind/on 6-day pace ({:.1}% vs {:.1}%, W*={w_star}); start {pr_workers} PR worker(s) and {actor_workers} actor overflow run(s)",
            input.u7 * 100.0,
            target_line * 100.0,
        ),
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "value is clamped to finite 0.0..=10000.0 after ceil()"
)]
fn ceil_to_usize(value: f64) -> usize {
    value.ceil().clamp(0.0, 10_000.0) as usize
}

/// Conservative forge-writer slots when rolling-window telemetry is absent.
pub fn conservative_slots(
    forge_writer_cap: usize,
    active_forge_writers: usize,
    working: usize,
) -> usize {
    let occupied = active_forge_writers.max(working);
    forge_writer_cap.saturating_sub(occupied)
}

/// Parse an RFC 3339 UTC timestamp (`YYYY-MM-DDTHH:MM:SSZ` or fractional) into Unix seconds.
///
/// # Errors
///
/// Returns `PacingError` if the timestamp is malformed or out of calendar range.
pub fn parse_rfc3339_utc_secs(ts: &str) -> Result<u64, PacingError> {
    let core = ts
        .strip_suffix('Z')
        .ok_or_else(|| PacingError::new(format!("timestamp {ts:?} must end with Z")))?;
    let core = core.split('.').next().unwrap_or(core);
    let Some((date, time)) = core.split_once('T') else {
        return Err(PacingError::new(format!(
            "timestamp {ts:?} missing T separator"
        )));
    };
    let (year, month, day) = parse_date_parts(date, ts)?;
    let (hour, min, sec) = parse_time_parts(time, ts)?;
    let days = days_from_civil(year, month, day);
    let secs = days * 86_400 + hour * 3_600 + min * 60 + sec;
    u64::try_from(secs)
        .map_err(|_| PacingError::new(format!("timestamp {ts:?} is before Unix epoch")))
}

fn parse_date_parts(date: &str, full: &str) -> Result<(i64, i64, i64), PacingError> {
    let mut parts = date.split('-');
    let (Some(y), Some(m), Some(d), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(PacingError::new(format!(
            "invalid date in timestamp {full:?}"
        )));
    };
    let year: i64 = y
        .parse()
        .map_err(|_| PacingError::new(format!("invalid year in timestamp {full:?}")))?;
    let month: i64 = m
        .parse()
        .map_err(|_| PacingError::new(format!("invalid month in timestamp {full:?}")))?;
    let day: i64 = d
        .parse()
        .map_err(|_| PacingError::new(format!("invalid day in timestamp {full:?}")))?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return Err(PacingError::new(format!(
            "date out of range in timestamp {full:?}"
        )));
    }
    Ok((year, month, day))
}

fn parse_time_parts(time: &str, full: &str) -> Result<(i64, i64, i64), PacingError> {
    let mut parts = time.split(':');
    let (Some(h), Some(m), Some(s), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(PacingError::new(format!(
            "invalid time in timestamp {full:?}"
        )));
    };
    let hour: i64 = h
        .parse()
        .map_err(|_| PacingError::new(format!("invalid hour in timestamp {full:?}")))?;
    let min: i64 = m
        .parse()
        .map_err(|_| PacingError::new(format!("invalid minute in timestamp {full:?}")))?;
    let sec: i64 = s
        .parse()
        .map_err(|_| PacingError::new(format!("invalid second in timestamp {full:?}")))?;
    if !(0..=23).contains(&hour) || !(0..=59).contains(&min) || !(0..=60).contains(&sec) {
        return Err(PacingError::new(format!(
            "time out of range in timestamp {full:?}"
        )));
    }
    Ok((hour, min, sec))
}

/// Howard Hinnant's civil-to-days algorithm (epoch 1970-01-01 = 0).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_input() -> PacingInput {
        PacingInput {
            u7: 0.20,
            days_to_reset: 5.0,
            u5: Some(0.30),
            five_hour_status: WindowStatus::Allowed,
            seven_day_status: WindowStatus::Allowed,
            is_using_overage: false,
            working: 0,
            t7: DEFAULT_T7,
            active_forge_writers: 0,
            forge_writer_cap: FORGE_WRITER_CAP,
            actor_overflow_cap: ACTOR_OVERFLOW_CAP,
        }
    }

    #[test]
    fn behind_splits_into_pr_and_actor_overflow() -> Result<(), PacingError> {
        let decision = evaluate_pacing(&base_input())?;
        assert_eq!(decision.status, PacingStatus::Behind);
        assert!((decision.target_line - (1.0 / 3.0)).abs() < 1e-9);
        assert!((decision.gap - ((1.0 / 3.0) - 0.20)).abs() < 1e-9);
        assert_eq!(decision.w_star, 13);
        assert_eq!(decision.total_to_start, 8);
        assert_eq!(decision.pr_workers, 5);
        assert_eq!(decision.actor_workers, 3);
        Ok(())
    }

    #[test]
    fn active_forge_writers_cap_pr_and_actor_overflow_capped_at_four() -> Result<(), PacingError> {
        let mut input = base_input();
        input.active_forge_writers = 5;
        let d = evaluate_pacing(&input)?;
        assert_eq!(d.total_to_start, 8);
        assert_eq!(d.pr_workers, 0);
        assert_eq!(d.actor_workers, 4);

        input.active_forge_writers = 3;
        let d = evaluate_pacing(&input)?;
        assert_eq!(d.pr_workers, 2);
        assert_eq!(d.actor_workers, 4);
        Ok(())
    }

    #[test]
    fn floor_five_when_on_line_g_zero_and_no_actors() -> Result<(), PacingError> {
        let mut input = base_input();
        input.days_to_reset = 7.0;
        input.u7 = 0.0;
        input.working = 2;
        input.active_forge_writers = 2;
        let d = evaluate_pacing(&input)?;
        assert_eq!(d.status, PacingStatus::Behind);
        assert!((d.gap - 0.0).abs() < 1e-12);
        assert_eq!(d.w_star, 5);
        assert_eq!(d.total_to_start, 3);
        assert_eq!(d.pr_workers, 3);
        assert_eq!(d.actor_workers, 0);

        input.active_forge_writers = 5;
        let d_full_forge = evaluate_pacing(&input)?;
        assert_eq!(d_full_forge.pr_workers, 0);
        assert_eq!(d_full_forge.actor_workers, 0);
        Ok(())
    }

    #[test]
    fn ahead_of_line_starts_zero_no_floor() -> Result<(), PacingError> {
        let mut input = base_input();
        input.u7 = 0.50;
        input.days_to_reset = 5.0;
        let d = evaluate_pacing(&input)?;
        assert_eq!(d.status, PacingStatus::Ahead);
        assert_eq!(d.total_to_start, 0);
        assert_eq!(d.pr_workers, 0);
        assert_eq!(d.actor_workers, 0);
        Ok(())
    }

    #[test]
    fn hold_5h_on_u5_threshold_or_rejected() -> Result<(), PacingError> {
        let mut input = base_input();
        input.u5 = Some(0.90);
        let d = evaluate_pacing(&input)?;
        assert_eq!(d.status, PacingStatus::Hold5h);
        assert_eq!(d.total_to_start, 0);

        input.u5 = Some(0.10);
        input.five_hour_status = WindowStatus::Rejected;
        let d2 = evaluate_pacing(&input)?;
        assert_eq!(d2.status, PacingStatus::Hold5h);
        assert_eq!(d2.total_to_start, 0);
        Ok(())
    }

    #[test]
    fn stop_beats_hold_and_behind() -> Result<(), PacingError> {
        let mut input = base_input();
        input.is_using_overage = true;
        input.u5 = Some(0.95);
        let d = evaluate_pacing(&input)?;
        assert_eq!(d.status, PacingStatus::Stop);
        assert_eq!(d.total_to_start, 0);

        input.is_using_overage = false;
        input.seven_day_status = WindowStatus::Rejected;
        let d2 = evaluate_pacing(&input)?;
        assert_eq!(d2.status, PacingStatus::Stop);
        Ok(())
    }

    #[test]
    fn target_line_clamps_to_one_in_day_six_to_seven() -> Result<(), PacingError> {
        let mut input = base_input();
        input.days_to_reset = 0.5;
        input.u7 = 0.90;
        let d = evaluate_pacing(&input)?;
        assert!((d.target_line - 1.0).abs() < 1e-12);
        assert_eq!(d.status, PacingStatus::Behind);
        Ok(())
    }

    #[test]
    fn rejects_invalid_pacing_inputs() {
        let mut bad = base_input();
        bad.u7 = 1.2;
        assert!(evaluate_pacing(&bad).is_err());

        bad = base_input();
        bad.days_to_reset = -0.1;
        assert!(evaluate_pacing(&bad).is_err());

        bad = base_input();
        bad.u5 = Some(-0.01);
        assert!(evaluate_pacing(&bad).is_err());

        bad = base_input();
        bad.t7 = 0.0;
        assert!(evaluate_pacing(&bad).is_err());
    }

    #[test]
    fn conservative_slots_respects_active_and_working() {
        assert_eq!(conservative_slots(5, 0, 0), 5);
        assert_eq!(conservative_slots(5, 2, 1), 3);
        assert_eq!(conservative_slots(5, 1, 4), 1);
        assert_eq!(conservative_slots(5, 6, 0), 0);
    }

    #[test]
    fn parses_rfc3339_timestamps() -> Result<(), PacingError> {
        assert_eq!(parse_rfc3339_utc_secs("1970-01-01T00:00:00Z")?, 0);
        assert_eq!(
            parse_rfc3339_utc_secs("2026-12-06T23:47:14Z")?,
            1_796_600_834
        );
        assert_eq!(
            parse_rfc3339_utc_secs("2026-12-06T23:47:14.999Z")?,
            1_796_600_834
        );
        assert!(parse_rfc3339_utc_secs("2026-12-06T23:47:14").is_err());
        assert!(parse_rfc3339_utc_secs("2026-13-06T00:00:00Z").is_err());
        Ok(())
    }
}
