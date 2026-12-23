//! What the suite would cost at a number of users (cost decision 0004,
//! point 5): each service's traffic profile times its users, summed per
//! metric, priced with the vendor price files, and every cent attributed
//! back to the services by their share of what was charged for, largest
//! remainder, so the services add up to the total.
//!
//! Pure, in whole cents (millionths of a dollar inside), so the `cost`
//! CLI and pane give the same numbers.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::pricing::{PriceFile, PricePlan, Scale};
use crate::traffic::{Driver, Traffic};

const MICRO_PER_CENT: u64 = 10_000;

/// One service to price: its name (a project path) and its profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceTraffic {
    pub name: String,
    pub traffic: Traffic,
    /// Whether `traffic` is the default profile standing in for one the
    /// service hasn't declared.
    pub default_profile: bool,
}

/// The estimate at one scale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Estimate {
    /// The scale's name, such as `Now`.
    pub scale: String,
    pub mau_per_product: u64,
    /// Every vendor together, a month.
    pub total_cents: u64,
    /// One per service, in the order given.
    pub services: Vec<ServiceCost>,
    /// One per price file, in the order given.
    pub vendors: Vec<VendorCost>,
    /// What gives first: a hard limit already passed, else the metric
    /// closest to its allowance while still inside it, else the furthest
    /// past one.
    pub tightest: Option<MetricUse>,
    /// Metrics some service uses that no price file meters: not priced.
    #[serde(default)]
    pub unpriced: Vec<String>,
}

/// A service's share of an estimate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceCost {
    pub name: String,
    /// The users its traffic was multiplied by.
    pub users: u64,
    pub cents: u64,
}

/// What one vendor would charge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VendorCost {
    pub vendor: String,
    /// The plan the estimate picked.
    pub plan: String,
    pub cents: u64,
    /// Metrics past a hard limit: the plan has no price past them, so the
    /// estimate stops there ("past free, no price").
    #[serde(default)]
    pub past_hard_limits: Vec<MetricUse>,
}

/// A metric's use against a plan's allowance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetricUse {
    pub vendor: String,
    pub metric: String,
    pub used: u64,
    pub included: u64,
}

impl MetricUse {
    /// Use as whole percent of the allowance, rounded down; `u64::MAX`
    /// when nothing is included.
    #[must_use]
    pub fn percent(&self) -> u64 {
        if self.included == 0 {
            return u64::MAX;
        }
        let p = u128::from(self.used) * 100 / u128::from(self.included);
        u64::try_from(p).unwrap_or(u64::MAX)
    }

    /// Whether `self` (`hard`: past its allowance is refused, not billed)
    /// says more about what gives first than `other` (`other_hard`): a hard
    /// limit already passed, then a metric still inside its allowance (the
    /// next to start costing or stop working), then the furthest in.
    fn ranks_above(&self, hard: bool, other: &Self, other_hard: bool) -> bool {
        let rank = |m: &Self, h: bool| (h && m.used > m.included, m.used <= m.included);
        let (a, b) = (rank(self, hard), rank(other, other_hard));
        if a != b {
            return a > b;
        }
        self.tighter_than(other)
    }

    /// Whether `self` is further into its allowance than `other`.
    fn tighter_than(&self, other: &Self) -> bool {
        // used/included > other.used/other.included, without division.
        u128::from(self.used) * u128::from(other.included.max(1))
            > u128::from(other.used) * u128::from(self.included.max(1))
    }
}

/// The users a profile is multiplied by at `mau_per_product` with
/// `products` products.
#[must_use]
pub fn users(driver: Driver, mau_per_product: u64, products: u64) -> u64 {
    match driver {
        Driver::Own => mau_per_product,
        Driver::Suite => mau_per_product.saturating_mul(products),
        Driver::None => 0,
    }
}

/// Price `services` at `scale` with `products` products.
#[must_use]
pub fn estimate(
    services: &[ServiceTraffic],
    products: u64,
    scale: &Scale,
    prices: &[PriceFile],
) -> Estimate {
    let mau = scale.mau_per_product;
    let service_users: Vec<u64> = services
        .iter()
        .map(|s| users(s.traffic.driver, mau, products))
        .collect();
    let usage: Vec<BTreeMap<String, u64>> = services
        .iter()
        .zip(&service_users)
        .map(|(s, &u)| s.traffic.usage(u))
        .collect();
    let totals = sum_metrics(&usage);
    let total = |metric: &str| totals.get(metric).copied().unwrap_or(0);
    let shares = |metric: &str| -> Vec<u64> {
        usage
            .iter()
            .map(|u| u.get(metric).copied().unwrap_or(0))
            .collect()
    };

    let mut service_cents = vec![0_u64; services.len()];
    let mut vendors = Vec::new();
    let mut tightest: Option<MetricUse> = None;
    let mut tight_hard = false;
    let mut metered_anywhere = std::collections::BTreeSet::new();

    for file in prices {
        let Some(plan) = pick_plan(file, &total) else {
            continue;
        };
        // Millionths of a dollar attributed to each service by this vendor.
        let mut weights = vec![0_u64; services.len()];
        let fee_micro = plan.cents_a_month.saturating_mul(MICRO_PER_CENT);
        let fee_shares = plan.fee_metric().map_or_else(Vec::new, &shares);
        add_split(&mut weights, fee_micro, &fee_shares);
        let mut metered_micro = 0_u64;
        let mut past = Vec::new();
        for m in &plan.metered {
            metered_anywhere.insert(m.metric.as_str());
            let used = total(&m.metric);
            let mu = MetricUse {
                vendor: file.vendor.clone(),
                metric: m.metric.clone(),
                used,
                included: m.included,
            };
            let hard = m.price_micro_usd.is_none();
            if m.included > 0
                && tightest
                    .as_ref()
                    .is_none_or(|t| mu.ranks_above(hard, t, tight_hard))
            {
                tight_hard = hard;
                tightest = Some(mu.clone());
            }
            match m.charge_micro_usd(used) {
                Some(micro) => {
                    metered_micro = metered_micro.saturating_add(micro);
                    add_split(&mut weights, micro, &shares(&m.metric));
                }
                None => past.push(mu),
            }
        }
        let cents = plan
            .cents_a_month
            .saturating_add(metered_micro.div_ceil(MICRO_PER_CENT));
        for (sc, part) in service_cents.iter_mut().zip(split(cents, &weights)) {
            *sc = sc.saturating_add(part);
        }
        vendors.push(VendorCost {
            vendor: file.vendor.clone(),
            plan: plan.name.clone(),
            cents,
            past_hard_limits: past,
        });
    }

    let unpriced = totals
        .iter()
        .filter(|(m, n)| **n > 0 && !metered_anywhere.contains(**m))
        .map(|(m, _)| (*m).to_string())
        .collect();
    Estimate {
        scale: scale.name.clone(),
        mau_per_product: mau,
        total_cents: vendors.iter().map(|v| v.cents).sum(),
        services: services
            .iter()
            .zip(service_users)
            .zip(service_cents)
            .map(|((s, users), cents)| ServiceCost {
                name: s.name.clone(),
                users,
                cents,
            })
            .collect(),
        vendors,
        tightest,
        unpriced,
    }
}

/// Every metric summed over the services.
fn sum_metrics(usage: &[BTreeMap<String, u64>]) -> BTreeMap<&str, u64> {
    let mut totals: BTreeMap<&str, u64> = BTreeMap::new();
    for used in usage {
        for (metric, &n) in used {
            let t = totals.entry(metric.as_str()).or_insert(0);
            *t = t.saturating_add(n);
        }
    }
    totals
}

/// The first plan that prices every metric past its allowance, else the
/// last plan.
fn pick_plan<'a>(file: &'a PriceFile, total: &impl Fn(&str) -> u64) -> Option<&'a PricePlan> {
    file.plan
        .iter()
        .find(|p| {
            p.metered
                .iter()
                .all(|m| m.charge_micro_usd(total(&m.metric)).is_some())
        })
        .or_else(|| file.plan.last())
}

/// Add `amount` to `weights` in proportion to `shares` (evenly when every
/// share is 0).
fn add_split(weights: &mut [u64], amount: u64, shares: &[u64]) {
    if amount == 0 || weights.is_empty() {
        return;
    }
    let shares = if shares.iter().all(|&s| s == 0) || shares.len() != weights.len() {
        vec![1; weights.len()]
    } else {
        shares.to_vec()
    };
    for (w, part) in weights.iter_mut().zip(split(amount, &shares)) {
        *w = w.saturating_add(part);
    }
}

/// Split `total` in proportion to `weights` by largest remainder, so the
/// parts add up to `total` exactly. Ties go to the earlier entry; with no
/// weight at all, it splits evenly.
#[must_use]
pub fn split(total: u64, weights: &[u64]) -> Vec<u64> {
    if weights.is_empty() {
        return Vec::new();
    }
    let all: u128 = weights.iter().map(|&w| u128::from(w)).sum();
    let (weights, all): (Vec<u128>, u128) = if all == 0 {
        (vec![1; weights.len()], weights.len() as u128)
    } else {
        (weights.iter().map(|&w| u128::from(w)).collect(), all)
    };
    let t = u128::from(total);
    let mut parts: Vec<u128> = weights.iter().map(|w| t * w / all).collect();
    let mut rest: Vec<(usize, u128)> = weights
        .iter()
        .enumerate()
        .map(|(i, w)| (i, t * w % all))
        .collect();
    rest.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let given: u128 = parts.iter().sum();
    let left = usize::try_from(t - given).unwrap_or(usize::MAX);
    for &(i, _) in rest.iter().take(left) {
        parts[i] += 1;
    }
    parts
        .into_iter()
        .map(|p| u64::try_from(p).unwrap_or(u64::MAX))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pricing::{parse_price_file, parse_scales};
    use crate::traffic::parse_default_traffic;

    fn default_traffic() -> Traffic {
        parse_default_traffic(include_str!("../../pricing/default-traffic.toml"))
            .expect("default")
            .traffic
    }

    fn prices() -> Vec<PriceFile> {
        vec![
            parse_price_file(include_str!("../../pricing/cloudflare.toml")).expect("cf"),
            parse_price_file(include_str!("../../pricing/auth0.toml")).expect("auth0"),
        ]
    }

    fn five_products() -> Vec<ServiceTraffic> {
        [
            "bear_down",
            "cahokia",
            "controlled_chaos",
            "cookbook",
            "sparkhill",
        ]
        .iter()
        .map(|n| ServiceTraffic {
            name: (*n).to_string(),
            traffic: default_traffic(),
            default_profile: true,
        })
        .collect()
    }

    fn scale(name: &str) -> Scale {
        parse_scales(include_str!("../../pricing/scales.toml"))
            .expect("scales")
            .scale
            .into_iter()
            .find(|s| s.name == name)
            .expect("scale")
    }

    #[test]
    fn test_split_adds_up_and_follows_weights() {
        assert_eq!(split(10, &[1, 1, 1]), [4, 3, 3]);
        assert_eq!(split(100, &[3, 1]), [75, 25]);
        assert_eq!(split(5, &[0, 0]), [3, 2]);
        assert_eq!(split(0, &[5, 5]), [0, 0]);
        assert!(split(7, &[]).is_empty());
        let parts = split(1_234_567, &[13, 7, 999, 1]);
        assert_eq!(parts.iter().sum::<u64>(), 1_234_567);
    }

    #[test]
    fn test_now_is_the_workers_paid_fee_split_evenly() {
        let e = estimate(&five_products(), 5, &scale("Now"), &prices());
        assert_eq!(
            e.total_cents, 500,
            "inside every allowance: only the $5 plan"
        );
        assert_eq!(e.services.iter().map(|s| s.cents).sum::<u64>(), 500);
        assert!(
            e.services
                .iter()
                .all(|s| s.cents == 100 && s.users == 1_000)
        );
        assert!(e.vendors.iter().all(|v| v.past_hard_limits.is_empty()));
        assert!(e.unpriced.is_empty(), "{:?}", e.unpriced);
        let tight = e.tightest.expect("tightest");
        assert_eq!(
            (tight.metric.as_str(), tight.percent()),
            ("r2_storage_bytes", 50)
        );
    }

    #[test]
    fn test_100x_bills_overage_and_stops_at_auth0() {
        let e = estimate(&five_products(), 5, &scale("100x"), &prices());
        // 500,000 users × 40 requests = 20M, 10M past the included 10M at
        // $0.30 a million = $3.00; KV reads the same, at $0.50 = $5.00;
        // CPU 100M ms, 70M past at $0.02 = $1.40; R2 500 GB, 490 past at
        // $0.015 = $7.35; Analytics Engine 10M past at $0.25 = $2.50; D1
        // inside its allowances.
        let cf = &e.vendors[0];
        assert_eq!(cf.cents, 500 + 300 + 500 + 140 + 735 + 250);
        let auth0 = &e.vendors[1];
        assert_eq!(auth0.cents, 0);
        assert_eq!(auth0.past_hard_limits.len(), 1);
        assert_eq!(auth0.past_hard_limits[0].used, 150_000);
        let tight = e.tightest.expect("tightest");
        assert_eq!(
            (tight.vendor.as_str(), tight.metric.as_str()),
            ("Auth0", "auth0_mau")
        );
        assert_eq!(tight.percent(), 600);
        assert_eq!(
            e.total_cents,
            e.services.iter().map(|s| s.cents).sum::<u64>()
        );
    }

    #[test]
    fn test_suite_and_none_drivers_and_fixed_use() {
        let mut shared = default_traffic();
        shared.driver = Driver::Suite;
        shared.signed_in_percent = 0;
        let mut dev = default_traffic();
        dev.driver = Driver::None;
        dev.fixed.insert("workers_requests".into(), 30_000_000);
        let services = vec![
            ServiceTraffic {
                name: "telemetry".into(),
                traffic: shared,
                default_profile: false,
            },
            ServiceTraffic {
                name: "pane".into(),
                traffic: dev,
                default_profile: false,
            },
        ];
        let e = estimate(&services, 5, &scale("Now"), &prices());
        assert_eq!(e.services[0].users, 5_000);
        assert_eq!(e.services[1].users, 0);
        // 200,000 + 30M requests: 20.2M past at $0.30 = $6.06.
        assert_eq!(e.vendors[0].cents, 500 + 606);
        assert!(
            e.services[1].cents > e.services[0].cents,
            "pane drives the bill"
        );
    }

    #[test]
    fn test_unpriced_metrics_are_listed() {
        let mut t = default_traffic();
        t.per_user.insert("balldontlie_requests".into(), 3);
        let services = vec![ServiceTraffic {
            name: "bear_down".into(),
            traffic: t,
            default_profile: false,
        }];
        let e = estimate(&services, 1, &scale("Now"), &prices());
        assert_eq!(e.unpriced, ["balldontlie_requests"]);
    }
}
