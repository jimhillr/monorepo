//! Pure-Rust read-only vendor billing check (`operate/issues/jobs-free-tier-usage.md`,
//! `cost/issues/vendor-billing-automation-in-pane.md`).
//!
//! Ports `standards/scripts/billing-check.sh` (Cloudflare, GitHub, PostHog)
//! into zero-shell Rust so `jimhillr-operate-jobs` runs the daily billing
//! audit and persists a version-1 JSON report at `GET /v1/records/billing-check`
//! for `pane`'s Money page.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Embedded vendor budget files from `cost/budgets/` (cost decision 0002).
pub const CLOUDFLARE_BUDGET_TOML: &str = include_str!("../../../cost/budgets/cloudflare.toml");
pub const GITHUB_BUDGET_TOML: &str = include_str!("../../../cost/budgets/github.toml");
pub const POSTHOG_BUDGET_TOML: &str = include_str!("../../../cost/budgets/posthog.toml");

/// Status of one vendor billing check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BillingStatus {
    Green,
    Yellow,
    Red,
    Skipped,
}

/// Parsed subset of `cost/budgets/<vendor>.toml`.
#[derive(Debug, Clone, PartialEq)]
pub struct VendorBudget {
    pub vendor: String,
    pub mode: String,
    pub usd: f64,
    pub alert_usd: Option<f64>,
    pub period: String,
}

impl VendorBudget {
    /// Parses a `cost/budgets/<vendor>.toml` file line by line.
    #[must_use]
    pub fn parse(toml_text: &str, default_vendor: &str) -> Self {
        let mut vendor = default_vendor.to_string();
        let mut mode = "free".to_string();
        let mut usd = 0.0_f64;
        let mut alert_usd = None;
        let mut period = "month".to_string();

        for raw in toml_text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((lhs, rhs)) = line.split_once('=') else {
                continue;
            };
            let field = lhs.trim();
            let val = rhs.trim();
            let unquoted = val.trim_matches('"');
            match field {
                "vendor" if !unquoted.is_empty() => vendor = unquoted.to_string(),
                "mode" if !unquoted.is_empty() => mode = unquoted.to_string(),
                "period" if !unquoted.is_empty() => period = unquoted.to_string(),
                "usd" => {
                    if let Ok(n) = unquoted.parse::<f64>() {
                        usd = n;
                    }
                }
                "alert_usd" => {
                    if let Ok(n) = unquoted.parse::<f64>() {
                        alert_usd = Some(n);
                    }
                }
                _ => {}
            }
        }

        Self {
            vendor,
            mode,
            usd,
            alert_usd,
            period,
        }
    }

    #[must_use]
    pub fn is_billed(&self) -> bool {
        self.mode == "billed"
    }

    #[must_use]
    pub fn alert_threshold(&self) -> f64 {
        self.alert_usd.unwrap_or(0.8 * self.usd)
    }
}

/// One row of the version-1 `billing-check.json` report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BillingItem {
    pub vendor: String,
    pub check: String,
    pub status: BillingStatus,
    pub amount_usd: Option<f64>,
    pub budget_usd: f64,
    pub period: String,
    pub detail: String,
}

/// Version-1 `billing-check.json` report persisted at `GET /v1/records/billing-check`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BillingReport {
    pub version: u32,
    pub taken_at: String,
    pub red: u32,
    pub yellow: u32,
    pub skipped: u32,
    pub items: Vec<BillingItem>,
}

impl BillingReport {
    #[must_use]
    pub fn from_items(taken_at: impl Into<String>, items: Vec<BillingItem>) -> Self {
        let mut red = 0u32;
        let mut yellow = 0u32;
        let mut skipped = 0u32;
        for item in &items {
            match item.status {
                BillingStatus::Red => red = red.saturating_add(1),
                BillingStatus::Yellow => yellow = yellow.saturating_add(1),
                BillingStatus::Skipped => skipped = skipped.saturating_add(1),
                BillingStatus::Green => {}
            }
        }
        Self {
            version: 1,
            taken_at: taken_at.into(),
            red,
            yellow,
            skipped,
            items,
        }
    }

    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "billing-check: {} red, {} yellow, {} skipped ({} checks)",
            self.red,
            self.yellow,
            self.skipped,
            self.items.len()
        )
    }
}

/// Rates `amount` against `budget` using the same rule as `billing-check.sh`:
/// red over `budget.usd`, yellow past `alert_usd` (or 80% of `budget.usd` when
/// unset), green otherwise.
#[must_use]
pub fn evaluate_against_budget(budget: &VendorBudget, check: &str, amount: f64) -> BillingItem {
    let alert = budget.alert_threshold();
    let (status, detail) = if amount > budget.usd {
        (
            BillingStatus::Red,
            format!(
                "{check}: ${amount:.2}, over ${:.2}/{} budget",
                budget.usd, budget.period
            ),
        )
    } else if budget.usd > 0.0 && amount > alert {
        (
            BillingStatus::Yellow,
            format!(
                "{check}: ${amount:.2}, past ${alert:.2} alert line (budget ${:.2}/{})",
                budget.usd, budget.period
            ),
        )
    } else {
        (
            BillingStatus::Green,
            format!(
                "{check}: ${amount:.2} of ${:.2}/{} budget",
                budget.usd, budget.period
            ),
        )
    };
    BillingItem {
        vendor: budget.vendor.clone(),
        check: check.to_string(),
        status,
        amount_usd: Some(amount),
        budget_usd: budget.usd,
        period: budget.period.clone(),
        detail,
    }
}

/// Helper for a skipped vendor when its read-only billing credential is unset.
#[must_use]
pub fn skipped_item(budget: &VendorBudget, reason: &str) -> BillingItem {
    BillingItem {
        vendor: budget.vendor.clone(),
        check: "credentials".to_string(),
        status: BillingStatus::Skipped,
        amount_usd: None,
        budget_usd: budget.usd,
        period: budget.period.clone(),
        detail: reason.to_string(),
    }
}

/// Helper for an API error row.
#[must_use]
pub fn error_item(budget: &VendorBudget, check: &str, err: &str) -> BillingItem {
    BillingItem {
        vendor: budget.vendor.clone(),
        check: check.to_string(),
        status: BillingStatus::Red,
        amount_usd: None,
        budget_usd: budget.usd,
        period: budget.period.clone(),
        detail: err.to_string(),
    }
}

fn is_cf_paid_plan(id: &str) -> bool {
    id == "workers_paid"
        || id == "r2_paid"
        || id.starts_with("images_")
        || id.starts_with("stream_")
        || id.ends_with("_pro")
        || id.ends_with("_business")
        || id.ends_with("_enterprise")
        || id.ends_with("_paid")
}

/// Evaluates Cloudflare payment methods, subscriptions, and (when `billed`)
/// billing history for `period_prefix` (`YYYY-MM` or `YYYY`).
#[must_use]
pub fn evaluate_cloudflare(
    budget: &VendorBudget,
    payment_methods_body: Result<&str, &str>,
    subscriptions_body: Result<&str, &str>,
    history_body: Option<Result<&str, &str>>,
    period_prefix: &str,
) -> Vec<BillingItem> {
    let mut items = Vec::new();

    // 1. Payment methods
    match payment_methods_body {
        Err(e) => items.push(error_item(budget, "payment-methods", e)),
        Ok(body) => match serde_json::from_str::<Value>(body) {
            Err(e) => items.push(error_item(
                budget,
                "payment-methods",
                &format!("invalid JSON: {e}"),
            )),
            Ok(v) if v["success"].as_bool() != Some(true) => {
                items.push(error_item(
                    budget,
                    "payment-methods",
                    &format!("API error: {}", v["errors"]),
                ));
            }
            Ok(v) => {
                let count = v["result"].as_array().map_or(0, Vec::len);
                if count == 0 {
                    items.push(BillingItem {
                        vendor: budget.vendor.clone(),
                        check: "payment-methods".to_string(),
                        status: BillingStatus::Green,
                        amount_usd: Some(0.0),
                        budget_usd: budget.usd,
                        period: budget.period.clone(),
                        detail: "no payment method".to_string(),
                    });
                } else if budget.is_billed() {
                    items.push(BillingItem {
                        vendor: budget.vendor.clone(),
                        check: "payment-methods".to_string(),
                        status: BillingStatus::Green,
                        amount_usd: None,
                        budget_usd: budget.usd,
                        period: budget.period.clone(),
                        detail: format!(
                            "{count} payment method(s) on file, allowed (billed ${:.2}/{})",
                            budget.usd, budget.period
                        ),
                    });
                } else {
                    items.push(error_item(
                        budget,
                        "payment-methods",
                        &format!("{count} payment method(s) on file but budget mode is free"),
                    ));
                }
            }
        },
    }

    // 2. Subscriptions
    let subs_val = match subscriptions_body {
        Err(e) => {
            items.push(error_item(budget, "subscriptions", e));
            return items;
        }
        Ok(body) => match serde_json::from_str::<Value>(body) {
            Err(e) => {
                items.push(error_item(
                    budget,
                    "subscriptions",
                    &format!("invalid JSON: {e}"),
                ));
                return items;
            }
            Ok(v) if v["success"].as_bool() != Some(true) => {
                items.push(error_item(
                    budget,
                    "subscriptions",
                    &format!("API error: {}", v["errors"]),
                ));
                return items;
            }
            Ok(v) => v,
        },
    };

    let subs = subs_val["result"].as_array();
    if !budget.is_billed() {
        let mut paid = Vec::new();
        for s in subs.into_iter().flatten() {
            let price = s["price"].as_f64().unwrap_or(0.0);
            let plan = s["rate_plan"]["id"].as_str().unwrap_or("");
            if price > 0.0 || is_cf_paid_plan(plan) {
                paid.push(format!("{plan} (${price:.2})"));
            }
        }
        if paid.is_empty() {
            items.push(BillingItem {
                vendor: budget.vendor.clone(),
                check: "subscriptions".to_string(),
                status: BillingStatus::Green,
                amount_usd: Some(0.0),
                budget_usd: budget.usd,
                period: budget.period.clone(),
                detail: "no paid subscriptions".to_string(),
            });
        } else {
            items.push(error_item(
                budget,
                "subscriptions",
                &format!("paid subscription(s) on free budget: {}", paid.join(", ")),
            ));
        }
        return items;
    }

    // Billed mode: normalize committed subscription price to budget.period.
    let mut committed = 0.0_f64;
    for s in subs.into_iter().flatten() {
        let p = s["price"].as_f64().unwrap_or(0.0);
        let freq = s["frequency"]
            .as_str()
            .unwrap_or("monthly")
            .to_ascii_lowercase();
        let monthly = match freq.as_str() {
            "yearly" => p / 12.0,
            "quarterly" => p / 3.0,
            "weekly" => p * 52.0 / 12.0,
            _ => p,
        };
        committed += if budget.period == "year" {
            monthly * 12.0
        } else {
            monthly
        };
    }
    items.push(evaluate_against_budget(
        budget,
        &format!("subscriptions commit/{}", budget.period),
        committed,
    ));

    // 3. Billing history for period_prefix
    if let Some(hist_res) = history_body {
        match hist_res {
            Err(e) => items.push(error_item(budget, "billing-history", e)),
            Ok(body) => match serde_json::from_str::<Value>(body) {
                Err(e) => items.push(error_item(
                    budget,
                    "billing-history",
                    &format!("invalid JSON: {e}"),
                )),
                Ok(v) if v["success"].as_bool() != Some(true) => {
                    items.push(error_item(
                        budget,
                        "billing-history",
                        &format!("API error: {}", v["errors"]),
                    ));
                }
                Ok(v) => {
                    let billed: f64 = v["result"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|row| {
                            row["occurred_at"]
                                .as_str()
                                .is_some_and(|d| d.starts_with(period_prefix))
                        })
                        .filter_map(|row| row["amount"].as_f64())
                        .sum();
                    items.push(evaluate_against_budget(
                        budget,
                        &format!("billed {period_prefix}"),
                        billed,
                    ));
                }
            },
        }
    }

    items
}

/// Evaluates GitHub `/users/{user}/settings/billing/usage` response.
#[must_use]
pub fn evaluate_github(
    budget: &VendorBudget,
    usage_body: Result<&str, &str>,
    year: u32,
    month: u32,
) -> BillingItem {
    let body = match usage_body {
        Ok(b) => b,
        Err(e) => return error_item(budget, "billing-usage", e),
    };
    let v: Value = match serde_json::from_str(body) {
        Ok(v) => v,
        Err(e) => return error_item(budget, "billing-usage", &format!("invalid JSON: {e}")),
    };
    let items_arr = v["usageItems"].as_array();
    let net: f64 = items_arr
        .into_iter()
        .flatten()
        .filter_map(|i| i["netAmount"].as_f64())
        .sum();
    let lines = items_arr.map_or(0, Vec::len);

    if budget.is_billed() {
        evaluate_against_budget(budget, &format!("net billing usage {year}-{month}"), net)
    } else if net > 0.0 {
        error_item(
            budget,
            "billing-usage",
            &format!("${net:.2} billed in {year}-{month} on free budget"),
        )
    } else {
        BillingItem {
            vendor: budget.vendor.clone(),
            check: "billing-usage".to_string(),
            status: BillingStatus::Green,
            amount_usd: Some(0.0),
            budget_usd: budget.usd,
            period: budget.period.clone(),
            detail: format!("$0.00 net billing usage in {year}-{month} ({lines} usage lines)"),
        }
    }
}

/// Evaluates PostHog `/api/billing/` response.
#[must_use]
pub fn evaluate_posthog(budget: &VendorBudget, billing_body: Result<&str, &str>) -> BillingItem {
    let body = match billing_body {
        Ok(b) => b,
        Err(e) => return error_item(budget, "billing", e),
    };
    let v: Value = match serde_json::from_str(body) {
        Ok(v) => v,
        Err(e) => return error_item(budget, "billing", &format!("invalid JSON: {e}")),
    };
    let amount = v["current_total_amount_usd"]
        .as_f64()
        .or_else(|| {
            v["current_total_amount_usd"]
                .as_str()
                .and_then(|s| s.parse::<f64>().ok())
        })
        .unwrap_or(0.0);
    let active = v["has_active_subscription"].as_bool().unwrap_or(false);

    if budget.is_billed() {
        evaluate_against_budget(budget, "billed this period", amount)
    } else if active {
        error_item(
            budget,
            "billing",
            "active paid PostHog subscription on free budget",
        )
    } else if amount > 0.0 {
        error_item(
            budget,
            "billing",
            &format!("${amount:.2} billed this period on free budget"),
        )
    } else {
        let plan = v["subscription_level"]
            .as_str()
            .or_else(|| v["billing_plan"].as_str())
            .unwrap_or("free");
        BillingItem {
            vendor: budget.vendor.clone(),
            check: "billing".to_string(),
            status: BillingStatus::Green,
            amount_usd: Some(0.0),
            budget_usd: budget.usd,
            period: budget.period.clone(),
            detail: format!("no active subscription, $0.00 this period (plan {plan})"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_budgets_parse_expected_modes_and_caps() {
        let cf = VendorBudget::parse(CLOUDFLARE_BUDGET_TOML, "Cloudflare");
        assert_eq!(cf.mode, "billed");
        assert_eq!(cf.usd, 10.0);
        assert_eq!(cf.alert_usd, Some(5.0));

        let gh = VendorBudget::parse(GITHUB_BUDGET_TOML, "GitHub");
        assert_eq!(gh.mode, "free");
        assert_eq!(gh.usd, 0.0);

        let ph = VendorBudget::parse(POSTHOG_BUDGET_TOML, "PostHog");
        assert_eq!(ph.mode, "free");
        assert_eq!(ph.usd, 0.0);
    }

    #[test]
    fn cloudflare_billed_checks_history_and_committed_subscriptions() {
        let cf = VendorBudget::parse(CLOUDFLARE_BUDGET_TOML, "Cloudflare");
        let items = evaluate_cloudflare(
            &cf,
            Ok(r#"{"success":true,"result":[{"id":"pm1"}]}"#),
            Ok(
                r#"{"success":true,"result":[{"rate_plan":{"id":"workers_paid"},"price":5,"frequency":"monthly"}]}"#,
            ),
            Some(Ok(
                r#"{"success":true,"result":[{"occurred_at":"2026-12-15T00:00:00Z","amount":6.5},{"occurred_at":"2026-11-15T00:00:00Z","amount":99.0}]}"#,
            )),
            "2026-12",
        );
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].status, BillingStatus::Green); // 1 PM allowed on billed
        assert_eq!(items[1].status, BillingStatus::Green); // $5 <= $5 alert line
        assert_eq!(items[2].status, BillingStatus::Yellow); // $6.50 > $5 alert line, <= $10 budget

        // Over budget ($12 > $10) goes red.
        let over = evaluate_cloudflare(
            &cf,
            Ok(r#"{"success":true,"result":[]}"#),
            Ok(r#"{"success":true,"result":[]}"#),
            Some(Ok(
                r#"{"success":true,"result":[{"occurred_at":"2026-12-20T00:00:00Z","amount":12.0}]}"#,
            )),
            "2026-12",
        );
        assert_eq!(over[2].status, BillingStatus::Red);
    }

    #[test]
    fn github_and_posthog_free_budgets_flag_charges_or_paid_plans() {
        let gh = VendorBudget::parse(GITHUB_BUDGET_TOML, "GitHub");
        assert_eq!(
            evaluate_github(&gh, Ok(r#"{"usageItems":[{"netAmount":0}]}"#), 2026, 12).status,
            BillingStatus::Green
        );
        assert_eq!(
            evaluate_github(&gh, Ok(r#"{"usageItems":[{"netAmount":1.25}]}"#), 2026, 12).status,
            BillingStatus::Red
        );

        let ph = VendorBudget::parse(POSTHOG_BUDGET_TOML, "PostHog");
        assert_eq!(
            evaluate_posthog(
                &ph,
                Ok(r#"{"has_active_subscription":false,"current_total_amount_usd":"0.00","subscription_level":"free"}"#)
            )
            .status,
            BillingStatus::Green
        );
        assert_eq!(
            evaluate_posthog(
                &ph,
                Ok(r#"{"has_active_subscription":true,"current_total_amount_usd":"0.00"}"#)
            )
            .status,
            BillingStatus::Red
        );
    }
}
