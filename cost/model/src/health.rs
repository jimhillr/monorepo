//! `cost health`: one product's `health.json` for the runway bar
//! (`design_system` decision 0004, points 1, 2 and 9; format in the runway
//! bar plan, "How the level is made"). The levels, thresholds and modes
//! come from `design_system_health`, so the writer and every reader agree.
//!
//! No I/O: the CLI reads `runway.json`, the usage and billing files and
//! `standards/money/health.toml` and passes them in.

use chrono::NaiveDate;
use design_system_health::{Level, MoneyStatus, capacity_level, money_level};
use serde::{Deserialize, Serialize};

/// Jim's manual levels (DEG-109). Only Jim changes it, in a PR.
pub const HEALTH_OVERRIDES_FILE: &str = "standards/money/health.toml";

/// The suite's money signal, from `runway.json`. Only money in hand
/// counts (Jim, 2026-12-13): money owed to Jim counts toward `out`, so
/// while he fronts the costs this is `critical`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MoneySignal {
    pub level: &'static str,
    pub status: &'static str,
    /// Months of runway; `null` when nothing is being burned.
    pub months: Option<f64>,
}

impl MoneySignal {
    /// The money signal from a `runway.json` body (`cost money`). A body
    /// that isn't a runway reads as `unknown`.
    #[must_use]
    pub fn from_runway(runway: &serde_json::Value) -> Self {
        let status = runway
            .get("status")
            .and_then(serde_json::Value::as_str)
            .map_or(MoneyStatus::Unknown, MoneyStatus::parse);
        let months = runway
            .get("runway_months")
            .and_then(serde_json::Value::as_f64);
        let low_months = runway
            .get("low_months")
            .and_then(serde_json::Value::as_f64)
            .unwrap_or(design_system_health::DEFAULT_LOW_MONTHS);
        Self {
            level: money_level(status, months, low_months).as_str(),
            status: status.as_str(),
            months,
        }
    }

    fn level(&self) -> Level {
        Level::parse(self.level)
    }
}

/// One capacity meter in `health.json`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Meter {
    pub meter: String,
    pub used_pct: f64,
    /// The share used at the end of the meter's window at today's pace.
    pub projected_pct: f64,
    pub cap_hit: bool,
    pub level: &'static str,
}

impl Meter {
    fn new(meter: String, used: f64, limit: f64, projected_pct: Option<f64>) -> Option<Self> {
        if !used.is_finite() || !limit.is_finite() || used < 0.0 || limit < 0.0 {
            return None;
        }
        let cap_hit = used >= limit && (limit > 0.0 || used > 0.0);
        let used_pct = if limit > 0.0 {
            tenth(used / limit * 100.0)
        } else if used > 0.0 {
            100.0
        } else {
            0.0
        };
        let projected_pct = projected_pct.map_or(used_pct, tenth).max(used_pct);
        Some(Self {
            meter,
            used_pct,
            projected_pct,
            cap_hit,
            level: capacity_level(projected_pct, cap_hit).as_str(),
        })
    }

    fn level(&self) -> Level {
        Level::parse(self.level)
    }
}

fn tenth(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

/// The rows of the All Free Tier Usage JSON (`free-tiers.sh usage`, its
/// `items`) that can stop an app serving, and the meter each becomes.
/// The busiest of the last 7 full days is a whole window already, so its
/// share is its projection. Counts that only block a deploy (Workers,
/// Pages projects, buckets) are left out: they never stop a page.
pub const USAGE_METERS: [(&str, &str); 4] = [
    (
        "Workers requests, busiest day of 7",
        "cloudflare_workers_requests_day",
    ),
    (
        "D1 rows read, busiest day of 7",
        "cloudflare_d1_rows_read_day",
    ),
    (
        "D1 rows written, busiest day of 7",
        "cloudflare_d1_rows_written_day",
    ),
    ("D1 storage (bytes)", "cloudflare_d1_storage"),
];

/// The capacity meters in a usage file, against each item's free limit
/// (the cap that stops the app, not our lower budget). Rows that weren't
/// read (`skipped`) are left out.
#[must_use]
pub fn usage_meters(usage: &serde_json::Value) -> Vec<Meter> {
    let items = usage
        .get("items")
        .and_then(serde_json::Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let mut meters = Vec::new();
    for (item, meter) in USAGE_METERS {
        let Some(row) = items
            .iter()
            .find(|r| r.get("item").and_then(serde_json::Value::as_str) == Some(item))
        else {
            continue;
        };
        if row.get("status").and_then(serde_json::Value::as_str) == Some("skipped") {
            continue;
        }
        let num = |k: &str| row.get(k).and_then(serde_json::Value::as_f64);
        if let (Some(used), Some(free)) = (num("used"), num("free"))
            && let Some(m) = Meter::new(meter.to_string(), used, free, None)
        {
            meters.push(m);
        }
    }
    meters
}

/// One line of the Billing check's JSON Lines (`billing-check.sh` with
/// `BILLING_JSON` set): an amount against a vendor budget.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BillingLine {
    pub vendor: String,
    /// `billed` (this period's billing history) or `committed` (what the
    /// subscriptions commit to for the period).
    pub kind: String,
    pub amount_usd: f64,
    pub budget_usd: f64,
    pub period: String,
}

/// The vendor budget meters from the Billing check's JSON Lines. Amounts
/// are not projected: bills arrive as whole invoices, and a committed
/// price is already the whole period. Lines that don't parse are skipped.
#[must_use]
pub fn billing_meters(jsonl: &str) -> Vec<Meter> {
    jsonl
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<BillingLine>(l).ok())
        .filter_map(|b| {
            let name = format!("{}_{}_{}", b.vendor, b.kind, b.period);
            Meter::new(name, b.amount_usd, b.budget_usd, None)
        })
        .collect()
}

/// `standards/money/health.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OverridesFile {
    #[serde(default, rename = "override")]
    pub overrides: Vec<Override>,
}

/// One manual level Jim set by hand (DEG-109).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Override {
    /// The product's top-level folder, or `*` for every product.
    pub product: String,
    /// `good`, `watch` or `critical`.
    pub level: String,
    /// Why, in a sentence people can read.
    pub reason: String,
    /// The last day (UTC) it applies, `YYYY-MM-DD`.
    pub until: String,
}

impl Override {
    fn applies(&self, product: &str, today: NaiveDate) -> bool {
        (self.product == "*" || self.product == product)
            && self
                .until
                .parse::<NaiveDate>()
                .is_ok_and(|until| today <= until)
    }
}

/// Parses `standards/money/health.toml`: every override needs a known
/// level, a reason and an end date.
///
/// # Errors
///
/// The TOML error, or which override is missing what.
pub fn parse_overrides(text: &str) -> Result<OverridesFile, String> {
    let file: OverridesFile = toml::from_str(text).map_err(|e| e.to_string())?;
    for (i, o) in file.overrides.iter().enumerate() {
        if Level::parse(&o.level) == Level::Unknown {
            return Err(format!(
                "override {} ({}): level must be good, watch or critical, not {:?}",
                i + 1,
                o.product,
                o.level
            ));
        }
        if o.reason.trim().is_empty() {
            return Err(format!(
                "override {} ({}): needs a reason",
                i + 1,
                o.product
            ));
        }
        if o.until.parse::<NaiveDate>().is_err() {
            return Err(format!(
                "override {} ({}): until must be a date, YYYY-MM-DD, not {:?}",
                i + 1,
                o.product,
                o.until
            ));
        }
        if o.product.trim().is_empty() {
            return Err(format!("override {}: needs a product or \"*\"", i + 1));
        }
    }
    Ok(file)
}

/// One product's `health.json`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Health {
    pub product: String,
    /// What the bar shows: the worst of money, capacity and a manual level.
    pub level: &'static str,
    /// What servers do: follows capacity, or a manual level when one is
    /// on, never money (decision 0004, Jim's answer).
    pub mode: &'static str,
    pub money: MoneySignal,
    pub capacity: Vec<Meter>,
    #[serde(rename = "override")]
    pub manual: Option<Override>,
    /// When the data was made, RFC 3339 UTC.
    pub as_of: String,
}

/// Builds one product's health.
///
/// The bar's `level` is the worst of the money level, the worst capacity
/// meter and any manual level, so a manual level can raise the bar but
/// never hide a real problem. The `mode` follows the worst capacity meter,
/// or the manual level alone while one is on, so Jim can start shedding
/// for money reasons, or stop it for a test. Of several manual levels that
/// apply, the worst wins.
#[must_use]
pub fn health(
    product: &str,
    money: &MoneySignal,
    capacity: &[Meter],
    overrides: &OverridesFile,
    today: NaiveDate,
    as_of: &str,
) -> Health {
    let capacity_level = capacity
        .iter()
        .fold(Level::Unknown, |worst, m| worst.worse(m.level()));
    let manual = overrides
        .overrides
        .iter()
        .filter(|o| o.applies(product, today))
        .max_by_key(|o| level_rank(Level::parse(&o.level)))
        .cloned();
    let manual_level = manual.as_ref().map(|o| Level::parse(&o.level));
    let level = money
        .level()
        .worse(capacity_level)
        .worse(manual_level.unwrap_or(Level::Unknown));
    let mode = manual_level.unwrap_or(capacity_level).mode();
    Health {
        product: product.to_string(),
        level: level.as_str(),
        mode: mode.as_str(),
        money: money.clone(),
        capacity: capacity.to_vec(),
        manual,
        as_of: as_of.to_string(),
    }
}

fn level_rank(level: Level) -> u8 {
    match level {
        Level::Unknown => 0,
        Level::Good => 1,
        Level::Watch => 2,
        Level::Critical => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use design_system_health::{HealthReport, Mode};
    use serde_json::json;

    const AS_OF: &str = "2026-12-22T07:00:00Z";
    const AS_OF_SECS: i64 = 1_797_922_800;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap_or_default()
    }

    fn out() -> MoneySignal {
        MoneySignal::from_runway(&json!({"status": "out", "runway_months": 0.0, "low_months": 3}))
    }

    fn meter(name: &str, used: f64, free: f64) -> Meter {
        Meter::new(name.to_string(), used, free, None).unwrap_or_else(|| Meter {
            meter: String::new(),
            used_pct: 0.0,
            projected_pct: 0.0,
            cap_hit: false,
            level: "unknown",
        })
    }

    #[test]
    fn money_owed_to_jim_is_out_and_critical() {
        let m = out();
        assert_eq!(
            (m.level, m.status, m.months),
            ("critical", "out", Some(0.0))
        );
        let funded = MoneySignal::from_runway(&json!({"status": "funded", "runway_months": null}));
        assert_eq!(funded.level, "good");
        let low = MoneySignal::from_runway(
            &json!({"status": "low", "runway_months": 2.0, "low_months": 3}),
        );
        assert_eq!(low.level, "watch");
        let broken = MoneySignal::from_runway(&json!({"nope": 1}));
        assert_eq!((broken.level, broken.status), ("unknown", "unknown"));
    }

    #[test]
    fn red_for_money_alone_slows_nothing() {
        let caps = [meter(
            "cloudflare_workers_requests_day",
            30_000.0,
            100_000.0,
        )];
        let h = health(
            "bear_down",
            &out(),
            &caps,
            &OverridesFile::default(),
            day(22),
            AS_OF,
        );
        assert_eq!((h.level, h.mode), ("critical", "normal"));
    }

    #[test]
    fn capacity_sets_the_mode() {
        let caps = [meter("a", 72_000.0, 100_000.0), meter("b", 1.0, 100.0)];
        let h = health(
            "cookbook",
            &out(),
            &caps,
            &OverridesFile::default(),
            day(22),
            AS_OF,
        );
        assert_eq!((h.level, h.mode), ("critical", "conserve"));
        let hit = [meter("a", 100_000.0, 100_000.0)];
        let h = health(
            "cookbook",
            &out(),
            &hit,
            &OverridesFile::default(),
            day(22),
            AS_OF,
        );
        assert_eq!(h.mode, "shed");
        assert!(h.capacity[0].cap_hit);
    }

    #[test]
    fn no_data_is_unknown_in_normal_mode() {
        let none = MoneySignal::from_runway(&json!({}));
        let h = health(
            "gumby",
            &none,
            &[],
            &OverridesFile::default(),
            day(22),
            AS_OF,
        );
        assert_eq!((h.level, h.mode), ("unknown", "normal"));
    }

    #[test]
    fn manual_level_sets_the_mode_until_its_end_date() -> Result<(), String> {
        let file = parse_overrides(
            r#"
[[override]]
product = "bear_down"
level = "critical"
reason = "Planned move of the live Worker"
until = "2026-12-23"

[[override]]
product = "*"
level = "good"
reason = "Load test"
until = "2026-12-31"
"#,
        )?;
        let caps = [meter("a", 75.0, 100.0)];
        let h = health("bear_down", &out(), &caps, &file, day(23), AS_OF);
        assert_eq!((h.level, h.mode), ("critical", "shed"));
        assert_eq!(
            h.manual.as_ref().map(|o| o.level.as_str()),
            Some("critical")
        );
        // Expired for bear_down; the suite-wide "good" turns conserve off
        // but can't make the bar green while money is out.
        let h = health("bear_down", &out(), &caps, &file, day(24), AS_OF);
        assert_eq!((h.level, h.mode), ("critical", "normal"));
        let h = health("cookbook", &out(), &caps, &file, day(31), AS_OF);
        assert_eq!(h.mode, "normal");
        let h = health(
            "cookbook",
            &out(),
            &caps,
            &file,
            NaiveDate::from_ymd_opt(2027, 1, 1).unwrap_or_default(),
            AS_OF,
        );
        assert_eq!((h.mode, h.manual), ("conserve", None));
        Ok(())
    }

    #[test]
    fn overrides_need_a_level_reason_and_end_date() {
        assert!(parse_overrides("").is_ok());
        let bad_level = "[[override]]\nproduct = \"x\"\nlevel = \"red\"\nreason = \"r\"\nuntil = \"2026-12-31\"\n";
        assert!(parse_overrides(bad_level).is_err());
        let no_reason = "[[override]]\nproduct = \"x\"\nlevel = \"watch\"\nreason = \" \"\nuntil = \"2026-12-31\"\n";
        assert!(parse_overrides(no_reason).is_err());
        let bad_until =
            "[[override]]\nproduct = \"x\"\nlevel = \"watch\"\nreason = \"r\"\nuntil = \"soon\"\n";
        assert!(parse_overrides(bad_until).is_err());
        let no_until = "[[override]]\nproduct = \"x\"\nlevel = \"watch\"\nreason = \"r\"\n";
        assert!(parse_overrides(no_until).is_err());
        let extra = "[[override]]\nproduct = \"x\"\nlevel = \"watch\"\nreason = \"r\"\nuntil = \"2026-12-31\"\nby = \"agent\"\n";
        assert!(parse_overrides(extra).is_err());
    }

    #[test]
    fn usage_rows_become_meters() {
        let usage = json!({"version": 2, "items": [
            {"item": "Workers requests, busiest day of 7", "used": 75_000, "free": 100_000, "status": "yellow"},
            {"item": "D1 rows read, busiest day of 7", "used": 100, "free": 5_000_000, "status": "green"},
            {"item": "D1 rows written, busiest day of 7", "used": null, "free": 100_000, "status": "skipped"},
            {"item": "D1 storage (bytes)", "used": 4_600_000_000_u64, "free": 5_000_000_000_u64, "status": "red"},
            {"item": "Cloudflare Workers", "used": 40, "free": 100, "status": "green"}
        ]});
        let m = usage_meters(&usage);
        let got: Vec<(&str, f64, &str)> = m
            .iter()
            .map(|m| (m.meter.as_str(), m.used_pct, m.level))
            .collect();
        assert_eq!(
            got,
            [
                ("cloudflare_workers_requests_day", 75.0, "watch"),
                ("cloudflare_d1_rows_read_day", 0.0, "good"),
                ("cloudflare_d1_storage", 92.0, "critical"),
            ]
        );
        assert_eq!(usage_meters(&json!({})), Vec::new());
    }

    #[test]
    fn billing_lines_become_meters() {
        let jsonl = r#"{"vendor":"cloudflare","kind":"billed","amount_usd":5,"budget_usd":10,"period":"month"}
{"vendor":"cloudflare","kind":"committed","amount_usd":9.5,"budget_usd":10,"period":"month"}
{"vendor":"posthog","kind":"billed","amount_usd":0,"budget_usd":0,"period":"month"}
{"vendor":"github","kind":"billed","amount_usd":1,"budget_usd":0,"period":"month"}
not json
"#;
        let got: Vec<(String, &str, bool)> = billing_meters(jsonl)
            .into_iter()
            .map(|m| (m.meter, m.level, m.cap_hit))
            .collect();
        let want = [
            ("cloudflare_billed_month", "good", false),
            ("cloudflare_committed_month", "critical", false),
            ("posthog_billed_month", "good", false),
            ("github_billed_month", "critical", true),
        ];
        assert_eq!(got.len(), want.len());
        for ((m, l, c), (wm, wl, wc)) in got.iter().zip(want) {
            assert_eq!((m.as_str(), *l, *c), (wm, wl, wc));
        }
    }

    #[test]
    fn the_runway_bar_reads_what_we_write() -> Result<(), serde_json::Error> {
        let caps = [meter(
            "cloudflare_workers_requests_day",
            80_000.0,
            100_000.0,
        )];
        let h = health(
            "bear_down",
            &out(),
            &caps,
            &OverridesFile::default(),
            day(22),
            AS_OF,
        );
        let text = serde_json::to_string_pretty(&h)?;
        let r = HealthReport::parse(&text, AS_OF_SECS + 60);
        assert_eq!(r.product.as_deref(), Some("bear_down"));
        assert_eq!((r.level, r.mode), (Level::Critical, Mode::Conserve));
        assert_eq!(r.capacity_level(), Level::Watch);
        assert_eq!(r.money.map(|m| m.status), Some(MoneyStatus::Out));
        assert_eq!(r.as_of, Some(AS_OF_SECS));
        assert_eq!(r.manual, None);
        Ok(())
    }
}
