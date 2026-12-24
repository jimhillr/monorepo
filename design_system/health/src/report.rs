//! A product's health: the report `cost health` writes (format in the
//! runway bar plan, "How the level is made"), which the product's API
//! Worker holds, and the shorter answer that API gives the runway bar.

use crate::json::{self, Value};
use crate::thresholds::MoneyStatus;
use crate::thresholds::capacity_level;
use crate::{Level, Mode, STALE_AFTER_SECS};

/// The suite's money signal (one for every product, since sponsorships
/// fund the whole suite).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MoneySignal {
    pub level: Level,
    pub status: MoneyStatus,
    /// Months of runway; `None` when the ledger has no burn.
    pub months: Option<f64>,
}

/// One capacity meter: a free limit or vendor budget the product uses.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Meter {
    /// The meter's name, such as `workers_requests_day`.
    pub meter: String,
    pub used_pct: Option<f64>,
    /// The share used projected to the end of the meter's window.
    pub projected_pct: Option<f64>,
    pub level: Level,
}

/// Which half of the level made the bar yellow or red, so the explainer
/// can say why (decision 0004 point 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cause {
    /// The product's free limits or budgets: "may stop soon".
    Capacity,
    /// The suite's money: "costs more than sponsors give, and its maker
    /// pays the difference for now".
    Money,
}

/// One product's health.
///
/// Reading never fails: a missing, broken, too big or stale report, or one
/// with levels this version doesn't know, reads as `unknown` in normal
/// mode, which is what the bar shows when it can't reach the API.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HealthReport {
    pub product: Option<String>,
    /// What the bar shows: the worse of money and capacity.
    pub level: Level,
    /// What servers do: follows capacity, or Jim's manual level, only.
    pub mode: Mode,
    pub money: Option<MoneySignal>,
    pub capacity: Vec<Meter>,
    /// Jim's manual level from `standards/money/health.toml`, if one is on.
    pub manual: Option<Level>,
    /// When the data was made, in seconds since 1970 (UTC).
    pub as_of: Option<i64>,
}

impl HealthReport {
    /// The report for "no data": `unknown`, normal mode.
    #[must_use]
    pub fn unknown() -> Self {
        Self::default()
    }

    /// Reads a report as `cost health` writes it. `now` is the current
    /// time in seconds since 1970 (UTC); a report whose `as_of` is missing
    /// or older than 3 days reads as `unknown` in normal mode.
    #[must_use]
    pub fn parse(text: &str, now: i64) -> Self {
        let Some(doc) = json::parse(text) else {
            return Self::unknown();
        };
        let mut report = Self::from_value(&doc);
        let fresh = report
            .as_of
            .is_some_and(|as_of| now.saturating_sub(as_of) <= STALE_AFTER_SECS);
        if !fresh {
            report.level = Level::Unknown;
            report.mode = Mode::Normal;
        }
        report
    }

    /// Reads what `GET /v1/health` answered ([`Self::api_body`]). The API
    /// already answers `unknown` for an old report, so this needs no clock.
    #[must_use]
    pub fn from_api(body: &str) -> Self {
        json::parse(body).map_or_else(Self::unknown, |doc| Self::from_value(&doc))
    }

    /// What `GET /v1/health` answers for the `stored` report at `now`: the
    /// level, the mode, which half of the level caused it and when it was
    /// made. The months of runway, the meters' names and shares and the
    /// reason for a manual level stay in the Worker, since the bar shows
    /// none of them. A missing, broken or old report answers `unknown`.
    #[must_use]
    pub fn api_body(stored: &str, now: i64) -> String {
        let report = Self::parse(stored, now);
        let as_of = json::parse(stored).and_then(|doc| field(&doc, "as_of").map(str::to_string));
        let (Some(as_of), true) = (as_of, report.level != Level::Unknown) else {
            return format!(
                r#"{{"level":"{}","mode":"{}"}}"#,
                Level::Unknown.as_str(),
                Mode::Normal.as_str()
            );
        };
        let money = report.money.as_ref().map_or(Level::Unknown, |m| m.level);
        let mut out = format!(
            r#"{{"level":"{}","mode":"{}","money":{{"level":"{}"}},"capacity":[{{"level":"{}"}}],"as_of":"#,
            report.level.as_str(),
            report.mode.as_str(),
            money.as_str(),
            report.capacity_level().as_str(),
        );
        json::write_string(&mut out, &as_of);
        out.push('}');
        out
    }

    fn from_value(doc: &Value) -> Self {
        let text = |key| doc.get(key).and_then(Value::as_str);
        let manual = doc
            .get("override")
            .and_then(|o| o.get("level"))
            .and_then(Value::as_str)
            .map(Level::parse);
        Self {
            product: text("product").map(str::to_string),
            level: text("level").map_or_default(Level::parse),
            mode: text("mode").and_then(Mode::parse).unwrap_or_default(),
            money: doc.get("money").map(money_signal),
            capacity: doc
                .get("capacity")
                .map_or_default(Value::as_array)
                .iter()
                .map(meter)
                .collect(),
            manual,
            as_of: text("as_of").and_then(crate::time::parse_rfc3339),
        }
    }

    /// The worst capacity meter's level, `unknown` with no meters.
    #[must_use]
    pub fn capacity_level(&self) -> Level {
        self.capacity
            .iter()
            .fold(Level::Unknown, |worst, m| worst.worse(m.level))
    }

    /// Which half made the bar yellow or red; `None` while it is green,
    /// unknown, or set by hand. Capacity wins a tie, because "may stop
    /// soon" is the more urgent thing to tell people.
    #[must_use]
    pub fn cause(&self) -> Option<Cause> {
        if !matches!(self.level, Level::Watch | Level::Critical) {
            return None;
        }
        if self.capacity_level() == self.level {
            Some(Cause::Capacity)
        } else if self.money.as_ref().map(|m| m.level) == Some(self.level) {
            Some(Cause::Money)
        } else {
            None
        }
    }
}

/// The string under `key`, if there is one.
fn field<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key).and_then(Value::as_str)
}

fn money_signal(v: &Value) -> MoneySignal {
    MoneySignal {
        level: field(v, "level").map_or_default(Level::parse),
        status: field(v, "status").map_or_default(MoneyStatus::parse),
        months: v.get("months").and_then(Value::as_f64),
    }
}

/// A meter's own level wins; one without a known level is worked out from
/// its projected share (or `cap_hit`).
fn meter(v: &Value) -> Meter {
    let projected_pct = v.get("projected_pct").and_then(Value::as_f64);
    let cap_hit = v.get("cap_hit").and_then(Value::as_bool).unwrap_or(false);
    let stated = field(v, "level").map_or_default(Level::parse);
    let level = match (stated, projected_pct) {
        (Level::Unknown, Some(pct)) => capacity_level(pct, cap_hit),
        (Level::Unknown, None) if cap_hit => Level::Critical,
        (level, _) => level,
    };
    Meter {
        meter: field(v, "meter").unwrap_or_default().to_string(),
        used_pct: v.get("used_pct").and_then(Value::as_f64),
        projected_pct,
        level,
    }
}

#[cfg(test)]
mod tests {
    use super::{Cause, HealthReport, Level, Meter, MoneySignal, MoneyStatus};
    use crate::{Mode, STALE_AFTER_SECS};

    /// 2026-12-13T06:00:00Z, the plan's example `as_of`.
    const AS_OF: i64 = 1_797_141_600;

    /// The example file from the plan.
    const PLAN_EXAMPLE: &str = r#"{
      "product": "bear_down",
      "level": "critical",
      "mode": "conserve",
      "money": { "level": "critical", "status": "out", "months": 0 },
      "capacity": [
        { "meter": "workers_requests_day", "used_pct": 58, "projected_pct": 74, "level": "watch" }
      ],
      "override": null,
      "as_of": "2026-12-13T06:00:00Z"
    }"#;

    #[test]
    fn reads_the_plan_example() {
        let r = HealthReport::parse(PLAN_EXAMPLE, AS_OF + 3_600);
        assert_eq!(r.product.as_deref(), Some("bear_down"));
        assert_eq!((r.level, r.mode), (Level::Critical, Mode::Conserve));
        let money = MoneySignal {
            level: Level::Critical,
            status: MoneyStatus::Out,
            months: Some(0.0),
        };
        assert_eq!(r.money, Some(money));
        let meter = Meter {
            meter: "workers_requests_day".to_string(),
            used_pct: Some(58.0),
            projected_pct: Some(74.0),
            level: Level::Watch,
        };
        assert_eq!(r.capacity, vec![meter]);
        assert_eq!((r.manual, r.as_of), (None, Some(AS_OF)));
        assert_eq!(r.capacity_level(), Level::Watch);
        assert_eq!(r.cause(), Some(Cause::Money));
    }

    #[test]
    fn stale_edge_is_three_days() {
        let at_edge = HealthReport::parse(PLAN_EXAMPLE, AS_OF + STALE_AFTER_SECS);
        assert_eq!(
            (at_edge.level, at_edge.mode),
            (Level::Critical, Mode::Conserve)
        );
        let stale = HealthReport::parse(PLAN_EXAMPLE, AS_OF + STALE_AFTER_SECS + 1);
        assert_eq!((stale.level, stale.mode), (Level::Unknown, Mode::Normal));
        assert_eq!(stale.product.as_deref(), Some("bear_down"));
        assert_eq!(stale.cause(), None);
    }

    #[test]
    fn missing_or_bad_files_are_unknown() {
        for text in ["", "not json", "[]", "{}", r#"{"level":"good"}"#] {
            let r = HealthReport::parse(text, AS_OF);
            assert_eq!(
                (r.level, r.mode),
                (Level::Unknown, Mode::Normal),
                "{text:?}"
            );
        }
        let bad_time = r#"{"level":"good","as_of":"yesterday"}"#;
        assert_eq!(HealthReport::parse(bad_time, AS_OF).level, Level::Unknown);
    }

    #[test]
    fn unknown_fields_and_levels_read_as_unknown() {
        let text = r#"{"level":"purple","mode":"panic","new_field":{"x":[1,2]},
            "money":{"level":"amber","status":"broke"},"as_of":"2026-12-13T06:00:00Z"}"#;
        let r = HealthReport::parse(text, AS_OF);
        assert_eq!((r.level, r.mode), (Level::Unknown, Mode::Normal));
        let money = r.money.unwrap_or_default();
        assert_eq!(
            (money.level, money.status),
            (Level::Unknown, MoneyStatus::Unknown)
        );
    }

    #[test]
    fn meters_without_a_level_are_worked_out() {
        let text = r#"{"level":"critical","mode":"shed","as_of":"2026-12-13T06:00:00Z",
            "capacity":[{"meter":"a","projected_pct":71},{"meter":"b","cap_hit":true},
                        {"meter":"c","projected_pct":10,"level":"good"}]}"#;
        let r = HealthReport::parse(text, AS_OF);
        let levels: Vec<Level> = r.capacity.iter().map(|m| m.level).collect();
        assert_eq!(levels, [Level::Watch, Level::Critical, Level::Good]);
        assert_eq!(r.capacity_level(), Level::Critical);
        assert_eq!(r.cause(), Some(Cause::Capacity));
    }

    #[test]
    fn capacity_wins_a_tie_and_manual_has_no_cause() {
        let text = r#"{"level":"watch","mode":"conserve","as_of":"2026-12-13T06:00:00Z",
            "money":{"level":"watch","status":"low","months":2},
            "capacity":[{"meter":"d1_rows_read_day","projected_pct":80,"level":"watch"}]}"#;
        assert_eq!(
            HealthReport::parse(text, AS_OF).cause(),
            Some(Cause::Capacity)
        );
        let manual = r#"{"level":"critical","mode":"shed","as_of":"2026-12-13T06:00:00Z",
            "override":{"level":"critical","reason":"planned move","until":"2026-12-14"}}"#;
        let r = HealthReport::parse(manual, AS_OF);
        assert_eq!((r.manual, r.cause()), (Some(Level::Critical), None));
    }

    #[test]
    fn the_api_answers_what_the_bar_shows_and_no_more() {
        let body = HealthReport::api_body(PLAN_EXAMPLE, AS_OF + 3_600);
        assert_eq!(
            body,
            r#"{"level":"critical","mode":"conserve","money":{"level":"critical"},"capacity":[{"level":"watch"}],"as_of":"2026-12-13T06:00:00Z"}"#
        );
        let (full, short) = (
            HealthReport::parse(PLAN_EXAMPLE, AS_OF),
            HealthReport::from_api(&body),
        );
        assert_eq!(
            (short.level, short.mode, short.cause()),
            (full.level, full.mode, full.cause())
        );
    }

    #[test]
    fn a_manual_levels_reason_stays_in_the_worker() {
        let manual = r#"{"level":"critical","mode":"shed","as_of":"2026-12-13T06:00:00Z",
            "override":{"level":"critical","reason":"planned move","until":"2026-12-14"}}"#;
        let body = HealthReport::api_body(manual, AS_OF);
        assert!(!body.contains("planned move"), "{body}");
        let read = HealthReport::from_api(&body);
        assert_eq!((read.level, read.cause()), (Level::Critical, None));
    }

    #[test]
    fn the_api_answers_unknown_without_a_fresh_report() {
        let unknown = r#"{"level":"unknown","mode":"normal"}"#;
        for stored in ["", "not json", r#"{"level":"good"}"#] {
            assert_eq!(HealthReport::api_body(stored, AS_OF), unknown, "{stored}");
        }
        let old = HealthReport::api_body(PLAN_EXAMPLE, AS_OF + STALE_AFTER_SECS + 1);
        assert_eq!(old, unknown);
        for body in [unknown, "", "<!DOCTYPE html>", r#"{"error":"sign in"}"#] {
            assert_eq!(HealthReport::from_api(body).level, Level::Unknown, "{body}");
        }
    }

    #[test]
    fn green_has_no_cause() {
        let text = r#"{"level":"good","mode":"normal","as_of":"2026-12-13T06:00:00Z"}"#;
        let r = HealthReport::parse(text, AS_OF);
        assert_eq!((r.level, r.cause()), (Level::Good, None));
    }
}
