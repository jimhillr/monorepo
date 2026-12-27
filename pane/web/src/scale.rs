//! The Scale page: each product's users, what it costs this month and what
//! it would cost at each user level, from the snapshot's `scale`
//! (`pane_model::scale`, pane decision 0004, cost decision 0004).

use dioxus::prelude::*;
use pane_model::Snapshot;
use pane_model::scale::{Estimate, MetricUse, ProductTraffic, ScalePage};

use crate::address::Link;
use crate::money::{dollars_u, this_month};
use crate::route::Route;
use crate::view;

/// The decision behind the estimates.
const DECISION: &str = "cost/docs/decisions/0004-per-user-cost-estimates.md";
/// The users at each level.
const SCALES: &str = "cost/pricing/scales.toml";
/// The price files.
const PRICING_DIR: &str = "cost/pricing";
/// The to-do that brings measured traffic to the page.
const MEASURED_TODO: &str = "pane/issues/scale-page-measured-traffic.md";

/// A whole number with thousands separators: `25,000`.
pub fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A metric's plain name.
pub fn metric_label(metric: &str) -> &str {
    match metric {
        "workers_requests" => "Worker requests",
        "workers_cpu_ms" => "Worker CPU ms",
        "d1_rows_read" => "D1 rows read",
        "d1_rows_written" => "D1 rows written",
        "d1_storage_bytes" => "D1 storage",
        "kv_reads" => "KV reads",
        "kv_writes" => "KV writes",
        "kv_storage_bytes" => "KV storage",
        "r2_storage_bytes" => "R2 storage",
        "analytics_engine_points" => "Analytics Engine points",
        "auth0_mau" => "monthly active users",
        other => other,
    }
}

/// An amount of a metric: bytes as MB or GB, anything else grouped.
pub fn amount(metric: &str, n: u64) -> String {
    if metric.ends_with("_bytes") {
        if n >= 1_000_000_000 {
            return format!("{} GB", grouped(n / 1_000_000_000));
        }
        return format!("{} MB", grouped(n.div_ceil(1_000_000)));
    }
    grouped(n)
}

/// What gives first at a level, in words.
pub fn first_limit(e: &Estimate) -> String {
    let hard = e.vendors.iter().flat_map(|v| &v.past_hard_limits).next();
    if let Some(m) = hard {
        return format!(
            "{} {}: {} of {} free, past free with no price",
            m.vendor,
            metric_label(&m.metric),
            amount(&m.metric, m.used),
            amount(&m.metric, m.included)
        );
    }
    e.tightest.as_ref().map_or_else(
        || "Nothing metered".to_owned(),
        |m: &MetricUse| {
            format!(
                "{} {}: {}% of what the plan includes",
                m.vendor,
                metric_label(&m.metric),
                m.percent()
            )
        },
    )
}

/// The level's column heading: `Now (1,000)`.
pub fn level_heading(e: &Estimate) -> String {
    format!("{} ({} users)", e.scale, grouped(e.mau_per_product))
}

/// What a product cost this month: its own costs plus its share of the
/// shared ones, from the Money page's month.
pub fn actual_cents(snapshot: &Snapshot, project: &str) -> Option<u64> {
    let month = this_month(&snapshot.costs)?;
    let m = month.project(project)?;
    Some(m.direct_cost_cents.saturating_add(m.shared_cost_cents))
}

#[component]
pub fn Scale() -> Element {
    rsx! {
        h1 { "Scale" }
        crate::WithSnapshot { body: move |s: Snapshot| rsx! { ScaleBody { snapshot: s } } }
    }
}

#[component]
fn ScaleBody(snapshot: Snapshot) -> Element {
    let page = snapshot.scale.clone();
    let commit = snapshot.commit.clone();
    if page.levels.is_empty() {
        return rsx! {
            p { class: "muted", "This snapshot has no cost estimates. They come from cost/pricing/ and each product's docs/cost.toml." }
        };
    }
    let month = this_month(&snapshot.costs).map_or_else(String::new, |m| m.month.clone());
    let levels = page.levels.clone();
    // Whether the filter bar leaves some of the suite's estimate out.
    let part = page.is_part();
    let none = page.products.is_empty() && page.services.is_empty();
    let actual_total: u64 = page
        .products
        .iter()
        .chain(&page.services)
        .filter_map(|p| actual_cents(&snapshot, &p.project))
        .sum();
    rsx! {
        p {
            "Each product's users, what it costs this month, and what it would cost a month at more users. "
            "An estimate is each product's traffic for one user times the users at that level, priced with "
            a { href: "{view::github_tree_url(&commit, PRICING_DIR)}", "our price files" }
            " ("
            a { href: "{view::github_file_url(&commit, DECISION)}", "cost decision 0004" }
            "). Levels are users per product, from "
            a { href: "{view::github_file_url(&commit, SCALES)}", "scales.toml" }
            "."
        }
        if none {
            p { role: "note", "data-testid": "scale-none-shown",
                "None of the projects shown is in the estimates. They price products in preview or live, and services that declare their traffic."
            }
        } else {
        section { class: "group", "data-testid": "scale-products",
            h2 { "Products" }
            if part {
                p { class: "muted", role: "note", "data-testid": "scale-part-note",
                    "These are the shown projects' part of the whole suite's estimate. Each vendor's free allowance is shared with the rest, so on their own they would cost a different amount."
                }
            }
            div { class: "table-scroll", tabindex: "0", role: "region", "aria-label": "Products by user level",
            table { class: "rotation money",
                thead {
                    tr {
                        th { scope: "col", "Product" }
                        th { scope: "col", class: "num", "Users a month" }
                        th { scope: "col", class: "num", "Cost in {month}" }
                        for e in levels.iter() {
                            th { key: "{e.scale}", scope: "col", class: "num", "{level_heading(e)}" }
                        }
                    }
                }
                tbody {
                    for p in page.products.iter() {
                        ProductRow { key: "{p.project}", p: p.clone(), page: page.clone(), actual: actual_cents(&snapshot, &p.project), commit: commit.clone() }
                    }
                    for p in page.services.iter() {
                        ProductRow { key: "{p.project}", p: p.clone(), page: page.clone(), actual: actual_cents(&snapshot, &p.project), commit: commit.clone() }
                    }
                }
                tfoot {
                    tr {
                        th { scope: "row", "Total" }
                        td { class: "num" }
                        td { class: "num", "{dollars_u(actual_total)}" }
                        for e in levels.iter() {
                            td { key: "{e.scale}", class: "num", strong { "{dollars_u(page.shown_cents(e))}" } }
                        }
                    }
                }
            }
            }
            p { class: "muted", role: "note", "data-testid": "scale-measured-note",
                "Users are not measured yet, so every estimate is a guess. "
                a { href: "{view::github_file_url(&commit, MEASURED_TODO)}", "The to-do" }
                " adds each product's measured monthly users and traffic. This month's cost is the "
                Link { to: Route::Money {}, "Money page" }
                "'s own plus shared cost."
            }
        }
        section { class: "group", "data-testid": "scale-levels",
            h2 { "What gives first" }
            if part {
                p { class: "muted", "Vendors, plans and limits are the whole suite's: one account serves every product." }
            }
            div { class: "table-scroll", tabindex: "0", role: "region", "aria-label": "What gives first by user level",
            table { class: "rotation money",
                thead {
                    tr {
                        th { scope: "col", "Level" }
                        if part {
                            th { scope: "col", class: "num", "Shown, a month" }
                            th { scope: "col", class: "num", "Whole suite" }
                        } else {
                            th { scope: "col", class: "num", "A month" }
                        }
                        th { scope: "col", "By vendor" }
                        th { scope: "col", "First limit" }
                    }
                }
                tbody {
                    for e in levels.iter() {
                        tr { key: "{e.scale}",
                            th { scope: "row", "{level_heading(e)}" }
                            if part {
                                td { class: "num", strong { "{dollars_u(page.shown_cents(e))}" } }
                            }
                            td { class: "num", "{dollars_u(e.total_cents)}" }
                            td {
                                for v in e.vendors.iter() {
                                    span { key: "{v.vendor}", class: "vendor", "{v.vendor} ({v.plan}) {dollars_u(v.cents)}. " }
                                }
                            }
                            td { class: if e.vendors.iter().any(|v| !v.past_hard_limits.is_empty()) { "over" } else { "" },
                                "{first_limit(e)}"
                            }
                        }
                    }
                }
            }
            }
        }
        section { class: "group", "data-testid": "scale-traffic",
            h2 { "What one user does a month" }
            p { class: "muted", "The traffic profile each estimate multiplies. A guess until measured." }
            for p in page.products.iter().chain(page.services.iter()) {
                TrafficProfile { key: "{p.project}", p: p.clone(), commit: commit.clone() }
            }
        }
        }
        if !page.not_yet.is_empty() {
            section { class: "group", "data-testid": "scale-not-yet",
                h2 { "Not counted yet" }
                p { class: "muted", "Products only count once they are in preview or live." }
                ul {
                    for (project, phase) in page.not_yet.iter() {
                        li { key: "{project}",
                            "{project}: "
                            if phase.is_empty() { "no phase yet" } else { "{phase}" }
                        }
                    }
                }
            }
        }
        section { class: "group", "data-testid": "scale-prices",
            h2 { "Prices" }
            ul {
                for v in page.prices.iter() {
                    li { key: "{v.vendor}",
                        a { href: "{v.source}", "{v.vendor}" }
                        ", checked {v.checked}"
                    }
                }
            }
        }
    }
}

#[component]
fn ProductRow(p: ProductTraffic, page: ScalePage, actual: Option<u64>, commit: String) -> Element {
    let segments: Vec<String> = p.project.split('/').map(str::to_owned).collect();
    let cents = page.cents_by_level(&p.project);
    rsx! {
        tr {
            th { scope: "row",
                Link { to: Route::ProjectPage { path: segments }, "{p.project}" }
                if p.default_profile {
                    br {}
                    a { class: "muted", href: "{view::github_file_url(&commit, &p.profile_file)}", "default profile" }
                }
            }
            td { class: "num",
                match p.measured_mau {
                    Some(n) => rsx! { "{grouped(n)}" },
                    None => rsx! { span { class: "muted", "Not measured" } },
                }
            }
            td { class: "num",
                match actual {
                    Some(c) => rsx! { "{dollars_u(c)}" },
                    None => rsx! { span { class: "muted", "None" } },
                }
            }
            for (i, c) in cents.iter().enumerate() {
                td { key: "{i}", class: "num", "{dollars_u(*c)}" }
            }
        }
    }
}

#[component]
fn TrafficProfile(p: ProductTraffic, commit: String) -> Element {
    let from = if p.default_profile {
        "the default profile"
    } else {
        "its cost.toml"
    };
    rsx! {
        details {
            summary {
                "{p.project}"
                span { class: "muted", " from {from}" }
                if p.guess { span { class: "muted", ", a guess" } }
            }
            table { class: "rotation money",
                tbody {
                    for (metric, n) in p.per_user.iter() {
                        tr { key: "{metric}",
                            th { scope: "row", "{metric_label(metric)}" }
                            td { class: "num", "{amount(metric, *n)}" }
                        }
                    }
                    tr {
                        th { scope: "row", "Signed in" }
                        td { class: "num", "{p.signed_in_percent}%" }
                    }
                }
            }
            p {
                a { href: "{view::github_file_url(&commit, &p.profile_file)}", "{p.profile_file}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pane_model::scale::VendorCost;

    fn level(past: Vec<MetricUse>, tight: Option<MetricUse>) -> Estimate {
        Estimate {
            scale: "Now".to_owned(),
            mau_per_product: 1_000,
            total_cents: 500,
            services: Vec::new(),
            vendors: vec![VendorCost {
                vendor: "Auth0".to_owned(),
                plan: "Free".to_owned(),
                cents: 0,
                past_hard_limits: past,
            }],
            tightest: tight,
            unpriced: Vec::new(),
        }
    }

    fn mau(used: u64) -> MetricUse {
        MetricUse {
            vendor: "Auth0".to_owned(),
            metric: "auth0_mau".to_owned(),
            used,
            included: 25_000,
        }
    }

    #[test]
    fn test_grouped_and_amounts() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(1_000), "1,000");
        assert_eq!(grouped(100_000), "100,000");
        assert_eq!(amount("r2_storage_bytes", 1_000_000), "1 MB");
        assert_eq!(amount("r2_storage_bytes", 500_000_000_000), "500 GB");
        assert_eq!(amount("workers_requests", 40), "40");
    }

    #[test]
    fn test_first_limit_names_a_passed_hard_limit_first() {
        let past = level(vec![mau(150_000)], Some(mau(150_000)));
        assert_eq!(
            first_limit(&past),
            "Auth0 monthly active users: 150,000 of 25,000 free, past free with no price"
        );
        let inside = level(Vec::new(), Some(mau(1_500)));
        assert_eq!(
            first_limit(&inside),
            "Auth0 monthly active users: 6% of what the plan includes"
        );
        assert_eq!(first_limit(&level(Vec::new(), None)), "Nothing metered");
        assert_eq!(level_heading(&inside), "Now (1,000 users)");
    }

    #[test]
    fn test_metric_labels_fall_back_to_the_key() {
        assert_eq!(metric_label("kv_reads"), "KV reads");
        assert_eq!(metric_label("balldontlie_requests"), "balldontlie_requests");
    }
}
