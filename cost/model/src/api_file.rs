//! `<product>/docs/api.toml`: every endpoint on a product's API host, the
//! one access category each declares, and the data sources it serves
//! ([cost decision 0005](../../docs/decisions/0005-product-api-access-and-endpoint-revenue.md)).

use chrono::NaiveDate;
use serde::Deserialize;

/// Where a product with an API keeps its endpoint list, relative to the
/// project.
pub const API_FILE: &str = "docs/api.toml";

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApiFile {
    /// The API host, `api.<site>`.
    pub host: String,
    /// The product's own site, the only origin a site pass is minted for.
    pub site: String,
    #[serde(default)]
    pub source: Vec<Source>,
    #[serde(default)]
    pub endpoint: Vec<Endpoint>,
}

/// Where an endpoint's data comes from, and what its terms allow.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// Unique in the file; endpoints name it in `sources`.
    pub name: String,
    /// The terms or license page.
    #[serde(default)]
    pub terms: Option<String>,
    /// The "last updated" date the terms show, as written there.
    #[serde(default)]
    pub terms_updated: Option<String>,
    /// An SPDX license id, for open data.
    #[serde(default)]
    pub license: Option<String>,
    /// When someone last read the terms first-hand.
    #[serde(deserialize_with = "crate::cost_file::date")]
    pub read: NaiveDate,
    /// Whether the terms let third parties get this data from our API, paid
    /// or free. `false` keeps every endpoint that serves it `site-only`.
    pub api_resale: bool,
    /// The credit line the terms ask for, if any.
    #[serde(default)]
    pub credit: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
}

/// Who may call an endpoint. Every endpoint declares exactly one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Access {
    /// Only the product's own site, with a valid site pass. Anything else
    /// gets `403 site_only`, never a 402: no one can buy it.
    SiteOnly,
    /// The product's site with a site pass (free, shadow-billed), or anyone
    /// who pays for the call by HTTP 402, booked to this endpoint.
    Monetized,
    /// The caller's feature flag states and nothing else, at `/v1/flags`,
    /// for the product's own site only: its edge Worker over a service
    /// binding, or its pages with a site pass or the product's own sign-in
    /// token. Preview states only for a verified previewer. Anything else
    /// gets `403`; never 402, never product data (standards decision 0018).
    Flags,
}

impl Access {
    pub fn as_str(self) -> &'static str {
        match self {
            Access::SiteOnly => "site-only",
            Access::Monetized => "monetized",
            Access::Flags => "flags",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Endpoint {
    /// The path on the API host, such as `/v1/live/scoreboard.json`.
    pub path: String,
    pub access: Access,
    /// Names of `[[source]]` entries this endpoint serves data from. Empty
    /// means only our own data.
    #[serde(default)]
    pub sources: Vec<String>,
    /// Price a call in millionths of a US dollar. `monetized` only.
    #[serde(default)]
    pub price_micro_usd: Option<u64>,
    /// This endpoint's own receiving address. `monetized` only.
    #[serde(default)]
    pub pay_to: Option<String>,
    /// Upstream shares of this endpoint's gross. `monetized` only.
    #[serde(default)]
    pub share: Vec<Share>,
    /// Whether a page opens with this endpoint's answer (PERF-304), so it
    /// may never wait for a visitor check (cost decision 0007). `site-only`
    /// only.
    #[serde(default)]
    pub first_answer: bool,
    /// Answers one client may have in an hour without a site pass.
    #[serde(default)]
    pub unchecked_per_hour: Option<u32>,
    /// And in a UTC day.
    #[serde(default)]
    pub unchecked_per_day: Option<u32>,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Share {
    pub payee: String,
    /// Whole percent of the endpoint's gross.
    pub percent: u32,
    /// A source's terms, a written agreement, or Jim's own choice.
    pub why: String,
}

/// Parses a `docs/api.toml`.
///
/// # Errors
///
/// A one-line message, for an API-001 finding, when the text isn't valid
/// TOML or doesn't match the format (such as an endpoint with no `access`).
pub fn parse_api_file(text: &str) -> Result<ApiFile, String> {
    toml::from_str(text).map_err(|e| e.message().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "host = \"api.x.jimhillr.com\"\nsite = \"x.jimhillr.com\"\n";

    #[test]
    fn test_parses_all_three_categories() {
        let text = format!(
            "{BASE}[[endpoint]]\npath = \"/v1/a\"\naccess = \"site-only\"\n\
             [[endpoint]]\npath = \"/v1/b\"\naccess = \"monetized\"\nprice_micro_usd = 1000\npay_to = \"0x1\"\n\
             [[endpoint]]\npath = \"/v1/flags\"\naccess = \"flags\"\n"
        );
        let file = parse_api_file(&text).expect("parses");
        assert_eq!(file.endpoint[0].access, Access::SiteOnly);
        assert_eq!(file.endpoint[1].access, Access::Monetized);
        assert_eq!(file.endpoint[2].access, Access::Flags);
    }

    #[test]
    fn test_access_is_required_and_closed() {
        let missing = format!("{BASE}[[endpoint]]\npath = \"/v1/a\"\n");
        let err = parse_api_file(&missing).expect_err("no access");
        assert!(err.contains("access"), "{err}");
        for old in ["site", "site-or-402", "public", "open"] {
            let text = format!("{BASE}[[endpoint]]\npath = \"/v1/a\"\naccess = \"{old}\"\n");
            let err = parse_api_file(&text).expect_err(old);
            assert!(err.contains("unknown variant"), "{err}");
        }
    }

    #[test]
    fn test_rejects_unknown_fields_and_bad_dates() {
        let err = parse_api_file(&format!("{BASE}color = \"red\"\n")).expect_err("field");
        assert!(err.contains("unknown field"), "{err}");
        let text =
            format!("{BASE}[[source]]\nname = \"s\"\nread = \"Dec 13\"\napi_resale = true\n");
        let err = parse_api_file(&text).expect_err("date");
        assert!(err.contains("YYYY-MM-DD"), "{err}");
    }
}
