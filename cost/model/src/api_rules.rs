//! The API rules (API-001 to API-009, API-012) for `docs/api.toml`
//! ([cost/docs/api.md](../../docs/api.md)). Each endpoint declares exactly
//! one access category; the rules hold the category to its sources and
//! its money fields.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use chrono::NaiveDate;

use crate::api_file::{API_FILE, Access, ApiFile, Endpoint, parse_api_file};

/// API-004 fails a source whose terms were last read longer ago than this.
pub const TERMS_MAX_DAYS: i64 = 365;

/// The lowest price a `monetized` call may have: $0.001, which covers the
/// facilitator's fee (cost decision 0005, Cost at scale).
pub const MIN_PRICE_MICRO_USD: u64 = 1_000;

/// Paths every API Worker answers that are not product endpoints, so they
/// are never listed: health and version paths, and the site pass mint.
pub const NOT_ENDPOINTS: [&str; 7] = [
    "/livez",
    "/readyz",
    "/startupz",
    "/healthz",
    "/infoz",
    "/version.json",
    "/v1/pass",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ApiCode {
    /// The file doesn't parse: an endpoint with no `access`, or one that
    /// isn't `site-only` or `monetized`, lands here.
    Api001,
    /// `host` isn't `api.<site>`.
    Api002,
    /// A path that is empty, doesn't start with `/`, is listed twice, or is
    /// a health, version or pass path.
    Api003,
    /// A source that is unknown, listed twice, has no `terms` or `license`,
    /// or was read too long ago.
    Api004,
    /// A `monetized` endpoint serves a source with `api_resale = false`.
    Api005,
    /// A `monetized` endpoint without a price of at least $0.001 or its own
    /// `pay_to`, or two endpoints share a `pay_to`.
    Api006,
    /// A `site-only` endpoint carries a price, `pay_to` or shares.
    Api007,
    /// Shares over 100%, or a share of 0% or with no `why`.
    Api008,
    /// A `flags` endpoint that names a source, carries money fields or
    /// isn't at `/v1/flags`, or a second `flags` endpoint.
    Api009,
    /// A `first_answer` endpoint with no allowance for a client that has no
    /// site pass, or an allowance where there is no first answer.
    Api012,
}

impl ApiCode {
    pub fn as_str(self) -> &'static str {
        match self {
            ApiCode::Api001 => "API-001",
            ApiCode::Api002 => "API-002",
            ApiCode::Api003 => "API-003",
            ApiCode::Api004 => "API-004",
            ApiCode::Api005 => "API-005",
            ApiCode::Api006 => "API-006",
            ApiCode::Api007 => "API-007",
            ApiCode::Api008 => "API-008",
            ApiCode::Api009 => "API-009",
            ApiCode::Api012 => "API-012",
        }
    }
}

/// Printed as `error[API-005] bear_down/docs/api.toml: ...`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiFinding {
    pub code: ApiCode,
    pub path: String,
    pub message: String,
}

impl fmt::Display for ApiFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "error[{}] {}: {}",
            self.code.as_str(),
            self.path,
            self.message
        )
    }
}

/// Checks every product's `docs/api.toml`: `files` holds each project's
/// name and the file's text. `pay_to` must be unique across all of them.
pub fn check_api_files(files: &[(String, String)], today: NaiveDate) -> Vec<ApiFinding> {
    let mut findings = Vec::new();
    let mut pay_to: BTreeMap<String, String> = BTreeMap::new();
    for (project, text) in files {
        let path = format!("{project}/{API_FILE}");
        match parse_api_file(text) {
            Err(e) => findings.push(ApiFinding {
                code: ApiCode::Api001,
                path,
                message: format!(
                    "{e} (every [[endpoint]] needs access = \"site-only\", \"monetized\" or \"flags\")"
                ),
            }),
            Ok(file) => {
                let mut add = |code, message| {
                    findings.push(ApiFinding {
                        code,
                        path: path.clone(),
                        message,
                    });
                };
                check_file(&file, today, &mut add);
                check_pay_to_unique(project, &file, &mut pay_to, &mut add);
            }
        }
    }
    findings
}

/// API-006: no two endpoints, in any product, share a `pay_to`. `seen` maps
/// each address already met, lowercased, to where.
fn check_pay_to_unique(
    project: &str,
    file: &ApiFile,
    seen: &mut BTreeMap<String, String>,
    add: &mut impl FnMut(ApiCode, String),
) {
    for endpoint in &file.endpoint {
        let Some(address) = &endpoint.pay_to else {
            continue;
        };
        let here = format!("{project} {}", endpoint.path);
        if let Some(first) = seen.insert(address.to_lowercase(), here) {
            add(
                ApiCode::Api006,
                format!(
                    "{} shares pay_to {address} with {first}; each endpoint has its own address",
                    endpoint.path
                ),
            );
        }
    }
}

fn check_file(file: &ApiFile, today: NaiveDate, add: &mut impl FnMut(ApiCode, String)) {
    if file.host != format!("api.{}", file.site) {
        add(
            ApiCode::Api002,
            format!("host {} should be api.{}", file.host, file.site),
        );
    }
    let resale = check_sources(file, today, add);
    let mut paths = BTreeSet::new();
    let flags = file
        .endpoint
        .iter()
        .filter(|e| e.access == Access::Flags)
        .count();
    if flags > 1 {
        add(
            ApiCode::Api009,
            format!("{flags} flags endpoints; a product has at most one"),
        );
    }
    for endpoint in &file.endpoint {
        let path = &endpoint.path;
        if !path.starts_with('/') {
            add(ApiCode::Api003, format!("path `{path}` must start with /"));
        } else if NOT_ENDPOINTS.contains(&path.as_str()) {
            add(
                ApiCode::Api003,
                format!(
                    "{path} is a health, version or pass path, not a product endpoint; don't list it"
                ),
            );
        }
        if !paths.insert(path.as_str()) {
            add(ApiCode::Api003, format!("{path} is listed twice"));
        }
        for name in &endpoint.sources {
            match resale.get(name.as_str()) {
                None => add(
                    ApiCode::Api004,
                    format!("{path} names source `{name}`, which has no [[source]]"),
                ),
                Some(false) if endpoint.access == Access::Monetized => add(
                    ApiCode::Api005,
                    format!(
                        "{path} is monetized but serves `{name}`, whose terms forbid serving it to third parties (api_resale = false); make it site-only"
                    ),
                ),
                Some(_) => {}
            }
        }
        match endpoint.access {
            Access::Monetized => check_monetized(endpoint, add),
            Access::SiteOnly => check_site_only(endpoint, add),
            Access::Flags => check_flags(endpoint, add),
        }
        check_first_answer(endpoint, add);
    }
}

/// API-004 on each source; returns each name's `api_resale`.
fn check_sources<'a>(
    file: &'a ApiFile,
    today: NaiveDate,
    add: &mut impl FnMut(ApiCode, String),
) -> BTreeMap<&'a str, bool> {
    let mut resale = BTreeMap::new();
    for source in &file.source {
        let name = &source.name;
        if resale.insert(name.as_str(), source.api_resale).is_some() {
            add(ApiCode::Api004, format!("source `{name}` is listed twice"));
        }
        if source.terms.is_none() && source.license.is_none() {
            add(
                ApiCode::Api004,
                format!("source `{name}` has no terms URL or license"),
            );
        }
        let age = (today - source.read).num_days();
        if age > TERMS_MAX_DAYS {
            add(
                ApiCode::Api004,
                format!(
                    "source `{name}` terms last read {} ({age} days ago); read them again and update `read`",
                    source.read
                ),
            );
        }
    }
    resale
}

fn check_monetized(endpoint: &Endpoint, add: &mut impl FnMut(ApiCode, String)) {
    let path = &endpoint.path;
    match endpoint.price_micro_usd {
        Some(price) if price >= MIN_PRICE_MICRO_USD => {}
        Some(price) => add(
            ApiCode::Api006,
            format!("{path} price_micro_usd {price} is under the {MIN_PRICE_MICRO_USD} floor"),
        ),
        None => add(
            ApiCode::Api006,
            format!("{path} is monetized but has no price_micro_usd"),
        ),
    }
    if endpoint.pay_to.as_deref().is_none_or(str::is_empty) {
        add(
            ApiCode::Api006,
            format!("{path} is monetized but has no pay_to address of its own"),
        );
    }
    let mut total = 0;
    for share in &endpoint.share {
        total += share.percent;
        if share.percent == 0 || share.why.trim().is_empty() {
            add(
                ApiCode::Api008,
                format!(
                    "{path} share to {} needs a percent above 0 and a why",
                    share.payee
                ),
            );
        }
    }
    if total > 100 {
        add(
            ApiCode::Api008,
            format!("{path} shares add to {total}%, over 100%"),
        );
    }
}

/// The one path a `flags` endpoint uses.
pub const FLAGS_PATH: &str = "/v1/flags";

fn check_flags(endpoint: &Endpoint, add: &mut impl FnMut(ApiCode, String)) {
    let path = &endpoint.path;
    if path != FLAGS_PATH {
        add(
            ApiCode::Api009,
            format!("{path} is a flags endpoint, so its path is {FLAGS_PATH}"),
        );
    }
    if !endpoint.sources.is_empty() {
        add(
            ApiCode::Api009,
            format!(
                "{path} is a flags endpoint, so it serves only flag states and names no source"
            ),
        );
    }
    if endpoint.price_micro_usd.is_some() || endpoint.pay_to.is_some() || !endpoint.share.is_empty()
    {
        add(
            ApiCode::Api009,
            format!("{path} is a flags endpoint, so it takes no price, pay_to or shares"),
        );
    }
}

/// API-012: the first answer on a page never waits for a visitor check, and
/// nothing else is served without a pass (cost decision 0007).
fn check_first_answer(endpoint: &Endpoint, add: &mut impl FnMut(ApiCode, String)) {
    let path = &endpoint.path;
    let allowance = (endpoint.unchecked_per_hour, endpoint.unchecked_per_day);
    if !endpoint.first_answer {
        if allowance != (None, None) {
            add(
                ApiCode::Api012,
                format!(
                    "{path} has an unchecked allowance but isn't a first_answer; only a page's first answer goes without a site pass"
                ),
            );
        }
        return;
    }
    if endpoint.access != Access::SiteOnly {
        add(
            ApiCode::Api012,
            format!("{path} is a first_answer, so it is site-only"),
        );
    }
    if !matches!(allowance, (Some(hour), Some(day)) if 0 < hour && hour <= day) {
        add(
            ApiCode::Api012,
            format!(
                "{path} is a first_answer, so it needs unchecked_per_hour and unchecked_per_day, above 0 and the hour's no more than the day's"
            ),
        );
    }
}

fn check_site_only(endpoint: &Endpoint, add: &mut impl FnMut(ApiCode, String)) {
    if endpoint.price_micro_usd.is_some() || endpoint.pay_to.is_some() || !endpoint.share.is_empty()
    {
        add(
            ApiCode::Api007,
            format!(
                "{} is site-only, so it takes no price, pay_to or shares; make it monetized or drop them",
                endpoint.path
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "host = \"api.x.jimhillr.com\"\nsite = \"x.jimhillr.com\"\n\
        [[source]]\nname = \"closed\"\nterms = \"https://example.com/terms\"\nread = \"2026-12-13\"\napi_resale = false\n\
        [[source]]\nname = \"open\"\nlicense = \"CC-BY-4.0\"\nread = \"2026-12-13\"\napi_resale = true\n";

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 13).expect("date")
    }

    fn codes(body: &str) -> Vec<ApiCode> {
        check_api_files(&[("x".into(), format!("{HEAD}{body}"))], today())
            .into_iter()
            .map(|f| f.code)
            .collect()
    }

    const PAID: &str = "price_micro_usd = 1000\npay_to = \"0xA\"\n";

    #[test]
    fn test_clean_file_has_no_findings() {
        let body = format!(
            "[[endpoint]]\npath = \"/v1/scores\"\naccess = \"site-only\"\nsources = [\"closed\"]\n\
             [[endpoint]]\npath = \"/v1/picks\"\naccess = \"monetized\"\nsources = [\"open\"]\n{PAID}\
             [[endpoint.share]]\npayee = \"open\"\npercent = 10\nwhy = \"voluntary\"\n"
        );
        assert_eq!(codes(&body), vec![]);
    }

    #[test]
    fn test_missing_or_unknown_access_is_api_001() {
        assert_eq!(
            codes("[[endpoint]]\npath = \"/v1/a\"\n"),
            vec![ApiCode::Api001]
        );
        assert_eq!(
            codes("[[endpoint]]\npath = \"/v1/a\"\naccess = \"site-or-402\"\n"),
            vec![ApiCode::Api001]
        );
    }

    #[test]
    fn test_host_must_be_api_dot_site() {
        let file = "host = \"x-live.jimhillr.com\"\nsite = \"x.jimhillr.com\"\n";
        let found = check_api_files(&[("x".into(), file.into())], today());
        assert_eq!(found[0].code, ApiCode::Api002);
    }

    #[test]
    fn test_paths() {
        assert_eq!(
            codes("[[endpoint]]\npath = \"v1/a\"\naccess = \"site-only\"\n"),
            vec![ApiCode::Api003]
        );
        assert_eq!(
            codes("[[endpoint]]\npath = \"/livez\"\naccess = \"site-only\"\n"),
            vec![ApiCode::Api003]
        );
        assert_eq!(
            codes(
                "[[endpoint]]\npath = \"/v1/a\"\naccess = \"site-only\"\n[[endpoint]]\npath = \"/v1/a\"\naccess = \"site-only\"\n"
            ),
            vec![ApiCode::Api003]
        );
    }

    #[test]
    fn test_monetized_never_serves_a_closed_source() {
        let body = format!(
            "[[endpoint]]\npath = \"/v1/a\"\naccess = \"monetized\"\nsources = [\"closed\"]\n{PAID}"
        );
        assert_eq!(codes(&body), vec![ApiCode::Api005]);
    }

    #[test]
    fn test_unknown_and_stale_sources() {
        assert_eq!(
            codes("[[endpoint]]\npath = \"/v1/a\"\naccess = \"site-only\"\nsources = [\"nope\"]\n"),
            vec![ApiCode::Api004]
        );
        let stale = "host = \"api.x.jimhillr.com\"\nsite = \"x.jimhillr.com\"\n\
            [[source]]\nname = \"s\"\nread = \"2025-01-01\"\napi_resale = true\n";
        let found: Vec<_> = check_api_files(&[("x".into(), stale.into())], today())
            .into_iter()
            .map(|f| f.code)
            .collect();
        // No terms or license, and read too long ago.
        assert_eq!(found, vec![ApiCode::Api004, ApiCode::Api004]);
    }

    #[test]
    fn test_monetized_needs_price_and_own_address() {
        assert_eq!(
            codes("[[endpoint]]\npath = \"/v1/a\"\naccess = \"monetized\"\n"),
            vec![ApiCode::Api006, ApiCode::Api006]
        );
        assert_eq!(
            codes(
                "[[endpoint]]\npath = \"/v1/a\"\naccess = \"monetized\"\nprice_micro_usd = 10\npay_to = \"0xA\"\n"
            ),
            vec![ApiCode::Api006]
        );
        let body = format!(
            "[[endpoint]]\npath = \"/v1/a\"\naccess = \"monetized\"\n{PAID}\
             [[endpoint]]\npath = \"/v1/b\"\naccess = \"monetized\"\n{PAID}"
        );
        assert_eq!(codes(&body), vec![ApiCode::Api006]);
    }

    #[test]
    fn test_pay_to_is_unique_across_products() {
        let file = |site: &str| {
            format!(
                "host = \"api.{site}\"\nsite = \"{site}\"\n[[endpoint]]\npath = \"/v1/a\"\naccess = \"monetized\"\n{PAID}"
            )
        };
        let found = check_api_files(
            &[
                ("a".into(), file("a.jimhillr.com")),
                ("b".into(), file("b.jimhillr.com")),
            ],
            today(),
        );
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].code, ApiCode::Api006);
        assert_eq!(found[0].path, "b/docs/api.toml");
    }

    #[test]
    fn test_site_only_takes_no_money_fields() {
        assert_eq!(
            codes(&format!(
                "[[endpoint]]\npath = \"/v1/a\"\naccess = \"site-only\"\n{PAID}"
            )),
            vec![ApiCode::Api007]
        );
    }

    #[test]
    fn test_a_first_answer_needs_an_allowance_and_nothing_else_has_one() {
        let endpoint = |access: &str, more: &str| {
            codes(&format!(
                "[[endpoint]]\npath = \"/v1/a\"\naccess = \"{access}\"\n{more}"
            ))
        };
        let both = "unchecked_per_hour = 12\nunchecked_per_day = 60\n";
        let first =
            |allowance: &str| endpoint("site-only", &format!("first_answer = true\n{allowance}"));
        assert_eq!(first(both), vec![]);
        for wrong in [
            "",
            "unchecked_per_hour = 12\n",
            "unchecked_per_day = 60\n",
            "unchecked_per_hour = 0\nunchecked_per_day = 60\n",
            "unchecked_per_hour = 61\nunchecked_per_day = 60\n",
        ] {
            assert_eq!(first(wrong), vec![ApiCode::Api012], "{wrong}");
        }
        assert_eq!(endpoint("site-only", both), vec![ApiCode::Api012]);
        assert_eq!(
            endpoint("monetized", &format!("{PAID}first_answer = true\n{both}")),
            vec![ApiCode::Api012]
        );
    }

    #[test]
    fn test_shares() {
        let body = format!(
            "[[endpoint]]\npath = \"/v1/a\"\naccess = \"monetized\"\n{PAID}\
             [[endpoint.share]]\npayee = \"p\"\npercent = 80\nwhy = \"terms\"\n\
             [[endpoint.share]]\npayee = \"q\"\npercent = 30\nwhy = \" \"\n"
        );
        assert_eq!(codes(&body), vec![ApiCode::Api008, ApiCode::Api008]);
    }

    #[test]
    fn test_flags_endpoint() {
        assert_eq!(
            codes("[[endpoint]]\npath = \"/v1/flags\"\naccess = \"flags\"\n"),
            vec![]
        );
        assert_eq!(
            codes("[[endpoint]]\npath = \"/v1/flags/www\"\naccess = \"flags\"\n"),
            vec![ApiCode::Api009]
        );
        assert_eq!(
            codes("[[endpoint]]\npath = \"/v1/flagsx\"\naccess = \"flags\"\n"),
            vec![ApiCode::Api009]
        );
        assert_eq!(
            codes("[[endpoint]]\npath = \"/v1/flags\"\naccess = \"flags\"\nsources = [\"open\"]\n"),
            vec![ApiCode::Api009]
        );
        assert_eq!(
            codes(&format!(
                "[[endpoint]]\npath = \"/v1/flags\"\naccess = \"flags\"\n{PAID}"
            )),
            vec![ApiCode::Api009]
        );
        assert_eq!(
            codes(
                "[[endpoint]]\npath = \"/v1/flags\"\naccess = \"flags\"\n[[endpoint]]\npath = \"/v1/flags/b\"\naccess = \"flags\"\n"
            ),
            vec![ApiCode::Api009, ApiCode::Api009]
        );
    }
}
