//! `cost/pricing/`: the users at each scale (`scales.toml`) and one price
//! file per vendor (cost decision 0004, points 1 and 4).

use serde::Deserialize;

/// The pricing folder, repo-relative.
pub const PRICING_DIR: &str = "cost/pricing";
/// The scales file, repo-relative.
pub const SCALES_FILE: &str = "cost/pricing/scales.toml";

/// `cost/pricing/scales.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScalesFile {
    /// The `docs/project.toml` phases that count as a product with users.
    pub product_phases: Vec<String>,
    #[serde(default)]
    pub scale: Vec<Scale>,
}

/// One user level.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scale {
    /// `Now`, `5x`, `100x` or another level's name.
    pub name: String,
    /// Monthly active users per product.
    pub mau_per_product: u64,
}

/// Parses `scales.toml`: at least one scale, names unique, users rising.
///
/// # Errors
///
/// A one-line message when the file doesn't parse or breaks those rules.
pub fn parse_scales(text: &str) -> Result<ScalesFile, String> {
    let file: ScalesFile = toml::from_str(text).map_err(|e| e.message().to_string())?;
    if file.scale.is_empty() {
        return Err("no [[scale]]".to_string());
    }
    for pair in file.scale.windows(2) {
        if pair[1].mau_per_product <= pair[0].mau_per_product {
            return Err(format!(
                "scale `{}` has no more users than `{}`: list scales from fewest users up",
                pair[1].name, pair[0].name
            ));
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    for s in &file.scale {
        if !seen.insert(s.name.as_str()) {
            return Err(format!("scale `{}` is listed twice", s.name));
        }
    }
    Ok(file)
}

/// One vendor's prices, `cost/pricing/<vendor>.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PriceFile {
    pub vendor: String,
    /// The vendor page the prices came from.
    pub source: String,
    /// When someone last checked them, `YYYY-MM-DD`.
    pub checked: String,
    /// Cheapest first. The estimate takes the first plan that prices every
    /// metric past its allowance, else the last one.
    pub plan: Vec<PricePlan>,
}

/// A vendor plan.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PricePlan {
    pub name: String,
    /// The radar blip it belongs to.
    pub blip: String,
    /// The plan's fee a month, whole US cents.
    pub cents_a_month: u64,
    /// The metric whose use splits the plan fee between services; the
    /// first metered metric when left out.
    #[serde(default)]
    pub fee_split_by: Option<String>,
    #[serde(default)]
    pub metered: Vec<Metered>,
}

impl PricePlan {
    /// The metric the plan fee is split by.
    #[must_use]
    pub fn fee_metric(&self) -> Option<&str> {
        self.fee_split_by
            .as_deref()
            .or_else(|| self.metered.first().map(|m| m.metric.as_str()))
    }
}

/// What a plan includes of one metric a month, and its price past that.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metered {
    /// A traffic metric, such as `workers_requests`.
    pub metric: String,
    /// Included a month.
    pub included: u64,
    /// Millionths of a US dollar per [`Metered::per`] units past
    /// `included`; `None` makes `included` a hard limit.
    #[serde(default)]
    pub price_micro_usd: Option<u64>,
    /// Units the price is for, such as 1,000,000 requests.
    #[serde(default = "one")]
    pub per: u64,
}

fn one() -> u64 {
    1
}

impl Metered {
    /// What `used` costs past the allowance, in millionths of a dollar,
    /// rounded up; `None` when it is past a hard limit.
    #[must_use]
    pub fn charge_micro_usd(&self, used: u64) -> Option<u64> {
        let over = used.saturating_sub(self.included);
        if over == 0 {
            return Some(0);
        }
        let price = self.price_micro_usd?;
        let per = u128::from(self.per.max(1));
        let micro = (u128::from(over) * u128::from(price)).div_ceil(per);
        Some(u64::try_from(micro).unwrap_or(u64::MAX))
    }
}

/// Parses a vendor's price file: at least one plan, each metric once per
/// plan.
///
/// # Errors
///
/// A one-line message when the file doesn't parse or breaks those rules.
pub fn parse_price_file(text: &str) -> Result<PriceFile, String> {
    let file: PriceFile = toml::from_str(text).map_err(|e| e.message().to_string())?;
    if file.plan.is_empty() {
        return Err("no [[plan]]".to_string());
    }
    for plan in &file.plan {
        let mut seen = std::collections::BTreeSet::new();
        for m in &plan.metered {
            if !seen.insert(m.metric.as_str()) {
                return Err(format!("plan `{}` lists `{}` twice", plan.name, m.metric));
            }
        }
        if let Some(by) = &plan.fee_split_by
            && !seen.contains(by.as_str())
        {
            return Err(format!(
                "plan `{}` splits its fee by `{by}`, which it doesn't meter",
                plan.name
            ));
        }
    }
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_committed_files_parse() {
        let scales = parse_scales(include_str!("../../pricing/scales.toml")).expect("scales");
        let names: Vec<&str> = scales.scale.iter().map(|s| s.name.as_str()).collect();
        for want in ["Now", "5x", "100x"] {
            assert!(names.contains(&want), "scales.toml has {want}");
        }
        assert_eq!(scales.scale[0].mau_per_product, 1_000, "Jim's baseline");
        parse_price_file(include_str!("../../pricing/cloudflare.toml")).expect("cloudflare");
        parse_price_file(include_str!("../../pricing/auth0.toml")).expect("auth0");
    }

    #[test]
    fn test_scales_must_rise_and_be_unique() {
        let base = "product_phases = [\"live\"]\n";
        let two = |a: u64, an: &str, b: u64, bn: &str| {
            format!(
                "{base}[[scale]]\nname = \"{an}\"\nmau_per_product = {a}\n[[scale]]\nname = \"{bn}\"\nmau_per_product = {b}\n"
            )
        };
        assert!(parse_scales(&two(1, "a", 2, "b")).is_ok());
        assert!(parse_scales(&two(2, "a", 1, "b")).is_err());
        assert!(parse_scales(&two(1, "a", 2, "a")).is_err());
        assert!(parse_scales(base).is_err());
    }

    #[test]
    fn test_charge_rounds_up_and_hard_limits_have_none() {
        let m = Metered {
            metric: "workers_requests".into(),
            included: 10,
            price_micro_usd: Some(300_000),
            per: 1_000_000,
        };
        assert_eq!(m.charge_micro_usd(10), Some(0));
        assert_eq!(m.charge_micro_usd(11), Some(1));
        assert_eq!(m.charge_micro_usd(1_000_010), Some(300_000));
        let hard = Metered {
            price_micro_usd: None,
            ..m
        };
        assert_eq!(hard.charge_micro_usd(10), Some(0));
        assert_eq!(hard.charge_micro_usd(11), None);
    }

    #[test]
    fn test_price_file_rejects_repeats_and_unmetered_fee_split() {
        let head = "vendor = \"V\"\nsource = \"s\"\nchecked = \"2026-12-23\"\n[[plan]]\nname = \"P\"\nblip = \"B\"\ncents_a_month = 0\n";
        let m = "[[plan.metered]]\nmetric = \"a\"\nincluded = 1\n";
        assert!(parse_price_file(&format!("{head}{m}")).is_ok());
        assert!(parse_price_file(&format!("{head}{m}{m}")).is_err());
        let split = head.replace(
            "cents_a_month = 0\n",
            "cents_a_month = 0\nfee_split_by = \"b\"\n",
        );
        assert!(parse_price_file(&format!("{split}{m}")).is_err());
    }
}
