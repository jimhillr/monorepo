//! The Scale page: for each product, its users, what it costs this month
//! and what it would cost at each user level (pane decision 0004, built on
//! cost decision 0004).
//!
//! `pane_snapshot` reads `cost/pricing/` and every project's `[traffic]`
//! table, and [`build_scale`] prices the whole suite at each level in
//! `cost/pricing/scales.toml` with [`cost_model::estimate`], the same sums
//! `cost` does, so pane and plans never disagree. This month's actual cost
//! comes from [`crate::costs::Costs::history`].
//!
//! The filter bar narrows the products and services listed, never the
//! levels: products share each vendor's free allowance, so a level is only
//! right for the whole suite, and the projects shown get their part of it
//! ([`ScalePage::shown_cents`], pane decision 0007 item 8).

use cost_model::{Driver, PriceFile, ScalesFile, ServiceTraffic, Traffic, estimate};
pub use cost_model::{Estimate, MetricUse, VendorCost};
use serde::{Deserialize, Serialize};

/// Where pane's Worker answers with the [`ScalePage`], for agents.
pub const SCALE_URL: &str = "/api/v1/scale";

/// The suite priced at every level.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScalePage {
    /// One estimate per level in `scales.toml`, fewest users first. Empty
    /// when the checkout has no `cost/pricing/` (a test fixture).
    #[serde(default)]
    pub levels: Vec<Estimate>,
    /// Every product with users (its phase is in `product_phases`), in
    /// project order.
    #[serde(default)]
    pub products: Vec<ProductTraffic>,
    /// Shared-plane and dev-plane services with a `[traffic]` table: priced
    /// with the products, but not products themselves.
    #[serde(default)]
    pub services: Vec<ProductTraffic>,
    /// Products not yet counted: planned, building or on hold, with their
    /// phase.
    #[serde(default)]
    pub not_yet: Vec<(String, String)>,
    /// The price files used, with when each was last checked.
    #[serde(default)]
    pub prices: Vec<PriceSource>,
}

/// One product's or service's traffic profile, as the estimate used it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProductTraffic {
    /// The project's path, such as `bear_down`.
    pub project: String,
    /// Its `docs/project.toml` phase; empty for a service without one.
    pub phase: String,
    /// The file the profile came from: the project's `docs/cost.toml`, or
    /// the default profile.
    pub profile_file: String,
    /// Whether the default profile stands in for an undeclared one.
    pub default_profile: bool,
    /// Whether the numbers are a guess rather than measured.
    pub guess: bool,
    /// `own`, `suite` or `none`.
    pub driver: String,
    /// What one monthly active user costs it a month, by metric.
    #[serde(default)]
    pub per_user: Vec<(String, u64)>,
    /// Share of users who sign in, whole percent.
    pub signed_in_percent: u8,
    /// Monthly active users measured from live traffic; `None` until the
    /// traffic job reports them (pane/issues/scale-page-measured-traffic.md).
    #[serde(default)]
    pub measured_mau: Option<u64>,
}

/// A price file and when it was last checked against the vendor's page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriceSource {
    pub vendor: String,
    pub source: String,
    pub checked: String,
}

/// A project as the snapshot found it: its path, its `docs/project.toml`
/// plane and phase, and its `[traffic]` table if it declares one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectInput {
    pub project: String,
    pub plane: String,
    pub phase: String,
    pub traffic: Option<Traffic>,
}

/// Where a project's profile lives.
fn cost_file(project: &str) -> String {
    format!("{project}/{}", cost_model::COST_FILE)
}

fn driver_name(d: Driver) -> &'static str {
    match d {
        Driver::Own => "own",
        Driver::Suite => "suite",
        Driver::None => "none",
    }
}

fn profile(input: &ProjectInput, traffic: &Traffic, default_profile: bool) -> ProductTraffic {
    ProductTraffic {
        project: input.project.clone(),
        phase: input.phase.clone(),
        profile_file: if default_profile {
            cost_model::DEFAULT_TRAFFIC_FILE.to_string()
        } else {
            cost_file(&input.project)
        },
        default_profile,
        guess: traffic.guess,
        driver: driver_name(traffic.driver).to_string(),
        per_user: traffic
            .per_user
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect(),
        signed_in_percent: traffic.signed_in_percent,
        measured_mau: None,
    }
}

/// Price the suite at every level: each product with users on its own
/// profile (or `default`), plus every other project that declares one.
#[must_use]
pub fn build_scale(
    projects: &[ProjectInput],
    default: &Traffic,
    scales: &ScalesFile,
    prices: &[PriceFile],
) -> ScalePage {
    let mut page = ScalePage {
        prices: prices
            .iter()
            .map(|p| PriceSource {
                vendor: p.vendor.clone(),
                source: p.source.clone(),
                checked: p.checked.clone(),
            })
            .collect(),
        ..ScalePage::default()
    };
    let mut services = Vec::new();
    for input in projects {
        let counted = scales.product_phases.contains(&input.phase);
        if input.plane == "product" && !counted {
            page.not_yet
                .push((input.project.clone(), input.phase.clone()));
            continue;
        }
        let (traffic, is_default) = match (&input.traffic, input.plane.as_str()) {
            (Some(t), _) => (t.clone(), false),
            (None, "product") => (default.clone(), true),
            (None, _) => continue,
        };
        let row = profile(input, &traffic, is_default);
        if input.plane == "product" {
            page.products.push(row);
        } else {
            page.services.push(row);
        }
        services.push(ServiceTraffic {
            name: input.project.clone(),
            traffic,
            default_profile: is_default,
        });
    }
    let products = u64::try_from(page.products.len()).unwrap_or(u64::MAX);
    page.levels = scales
        .scale
        .iter()
        .map(|s| estimate(&services, products, s, prices))
        .collect();
    page
}

impl ScalePage {
    /// What `project` would cost a month at each level, in cents.
    #[must_use]
    pub fn cents_by_level(&self, project: &str) -> Vec<u64> {
        self.levels
            .iter()
            .map(|e| {
                e.services
                    .iter()
                    .find(|s| s.name == project)
                    .map_or(0, |s| s.cents)
            })
            .collect()
    }

    /// Whether `project` is listed: in the estimates, and shown.
    fn lists(&self, project: &str) -> bool {
        let mut listed = self.products.iter().chain(&self.services);
        listed.any(|p| p.project == project)
    }

    /// The part of `level` the listed products and services make up, in
    /// cents. The level's total when nothing is narrowed.
    #[must_use]
    pub fn shown_cents(&self, level: &Estimate) -> u64 {
        level
            .services
            .iter()
            .filter(|s| self.lists(&s.name))
            .map(|s| s.cents)
            .sum()
    }

    /// Whether the levels price something that isn't listed, so what is
    /// listed is only a part of them.
    #[must_use]
    pub fn is_part(&self) -> bool {
        self.levels
            .iter()
            .flat_map(|level| &level.services)
            .any(|s| !self.lists(&s.name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cost_model::{parse_default_traffic, parse_price_file, parse_scales};

    fn default() -> Traffic {
        parse_default_traffic(include_str!("../../../cost/pricing/default-traffic.toml"))
            .map_or_else(|e| panic!("default: {e}"), |f| f.traffic)
    }

    fn scales() -> ScalesFile {
        parse_scales(include_str!("../../../cost/pricing/scales.toml"))
            .unwrap_or_else(|e| panic!("scales: {e}"))
    }

    fn prices() -> Vec<PriceFile> {
        [
            include_str!("../../../cost/pricing/cloudflare.toml"),
            include_str!("../../../cost/pricing/auth0.toml"),
        ]
        .iter()
        .map(|t| parse_price_file(t).unwrap_or_else(|e| panic!("prices: {e}")))
        .collect()
    }

    fn input(project: &str, plane: &str, phase: &str, traffic: Option<Traffic>) -> ProjectInput {
        ProjectInput {
            project: project.into(),
            plane: plane.into(),
            phase: phase.into(),
            traffic,
        }
    }

    #[test]
    fn test_counts_live_and_preview_products_and_lists_the_rest() {
        let mut declared = default();
        declared.guess = false;
        declared.per_user.insert("workers_requests".into(), 400);
        let projects = [
            input("bear_down", "product", "live", Some(declared)),
            input("cahokia", "product", "preview", None),
            input("cued", "product", "planned", None),
            input("pane", "dev", "", None),
        ];
        let page = build_scale(&projects, &default(), &scales(), &prices());
        let names: Vec<&str> = page.products.iter().map(|p| p.project.as_str()).collect();
        assert_eq!(names, ["bear_down", "cahokia"]);
        assert!(!page.products[0].default_profile && page.products[1].default_profile);
        assert_eq!(
            page.products[1].profile_file,
            cost_model::DEFAULT_TRAFFIC_FILE
        );
        assert_eq!(page.not_yet, [("cued".to_string(), "planned".to_string())]);
        assert!(page.services.is_empty(), "pane declares no traffic");
        assert_eq!(page.levels.len(), scales().scale.len());
        assert_eq!(page.prices.len(), 2);
    }

    #[test]
    fn test_each_level_adds_up_and_heavier_products_cost_more() {
        let mut heavy = default();
        heavy.per_user.insert("workers_requests".into(), 400);
        let projects = [
            input("bear_down", "product", "live", Some(heavy)),
            input("cookbook", "product", "live", None),
        ];
        let page = build_scale(&projects, &default(), &scales(), &prices());
        for level in &page.levels {
            let sum: u64 = level.services.iter().map(|s| s.cents).sum();
            assert_eq!(sum, level.total_cents, "{}", level.scale);
        }
        let bear = page.cents_by_level("bear_down");
        let cook = page.cents_by_level("cookbook");
        assert!(bear.iter().zip(&cook).all(|(b, c)| b >= c));
        assert!(bear.last() > bear.first(), "more users, more cost");
        assert_eq!(page.cents_by_level("nobody"), vec![0; page.levels.len()]);
    }

    #[test]
    fn a_scope_prices_the_part_of_each_level_its_projects_make_up() {
        let mut heavy = default();
        heavy.per_user.insert("workers_requests".into(), 400);
        let mut shared = default();
        shared.driver = Driver::Suite;
        let mut snapshot = crate::Snapshot::new("abc", "2026-12-26T12:00:00Z");
        snapshot.scale = build_scale(
            &[
                input("bear_down", "product", "live", Some(heavy)),
                input("cookbook", "product", "live", None),
                input("telemetry", "shared", "", Some(shared)),
            ],
            &default(),
            &scales(),
            &prices(),
        );
        snapshot.projects = ["bear_down", "cookbook", "telemetry", "pane"]
            .map(|path| crate::Project {
                path: path.into(),
                kind: "rust".into(),
                deploy_url: None,
                summary: None,
                status: crate::ProjectStatus::Active,
                plane: None,
            })
            .into();
        let whole = snapshot.scale.clone();
        assert!(!whole.is_part(), "nothing chosen is the whole suite");

        let chosen = |projects: &[&str]| {
            let scope = crate::scope::Scope {
                projects: projects.iter().map(|p| (*p).to_owned()).collect(),
                ..Default::default()
            };
            scope.apply(&snapshot).scale
        };
        let one = chosen(&["bear_down"]);
        let two = chosen(&["cookbook", "telemetry"]);
        let none = chosen(&["pane"]);
        assert!(one.is_part() && two.is_part() && none.is_part());
        assert_eq!(one.levels, whole.levels, "a level is the whole suite's");
        for (i, level) in whole.levels.iter().enumerate() {
            assert_eq!(whole.shown_cents(level), level.total_cents);
            assert_eq!(one.shown_cents(level), whole.cents_by_level("bear_down")[i]);
            // The parts add up to the suite.
            assert_eq!(
                one.shown_cents(level) + two.shown_cents(level),
                level.total_cents
            );
            assert_eq!(none.shown_cents(level), 0);
        }
    }

    #[test]
    fn test_shared_services_with_traffic_are_priced_beside_products() {
        let mut shared = default();
        shared.driver = Driver::Suite;
        let projects = [
            input("cookbook", "product", "live", None),
            input("telemetry", "shared", "", Some(shared)),
        ];
        let page = build_scale(&projects, &default(), &scales(), &prices());
        assert_eq!(page.services.len(), 1);
        assert_eq!(page.services[0].driver, "suite");
        assert!(
            page.levels[0]
                .services
                .iter()
                .any(|s| s.name == "telemetry")
        );
    }
}
