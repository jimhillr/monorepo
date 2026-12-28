//! The `http` eval kind: one request against the deployed site, checked for
//! its status, a header, a piece of the body and how long it took. Runs at
//! stage `cd`, right after a deploy (standards/docs/evals.md).

use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use evals_model::{Kind, ResultStatus};
use ureq::tls::{RootCerts, TlsConfig};

/// The largest body read, so a wrong URL can't fill the runner's memory.
const MAX_BODY: u64 = 20 * 1024 * 1024;

/// Every request gives up after this long.
const TIMEOUT: Duration = Duration::from_secs(30);

/// Sent with every request, so these checks can be told apart from people
/// in the site's analytics.
pub const USER_AGENT: &str = "jimhillr-evals/0.1 (synthetic check)";

/// Also sent with every request: the header the `telemetry` Worker and
/// other non-browser analytics drop (eval engine phase 3).
pub const SYNTHETIC_HEADER: (&str, &str) = ("x-jimhillr-synthetic", "1");

/// One response, as much of it as the checks need.
#[derive(Debug, Clone, Default)]
pub struct Response {
    pub status: u16,
    /// Header names in lower case.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub elapsed_ms: u64,
}

/// Sends requests. A trait so tests can answer without a network.
pub trait Fetch {
    /// Sends one request. `follow_redirects` is false when the eval expects
    /// a redirect itself. An `Err` means no response came back at all.
    fn fetch(&self, method: &str, url: &str, follow_redirects: bool) -> Result<Response, String>;
}

/// The real client: ureq, with HTTP error statuses returned as responses.
pub struct Client {
    follow: ureq::Agent,
    stay: ureq::Agent,
}

impl Client {
    pub fn new() -> Self {
        let agent = |redirects: u32| {
            ureq::Agent::config_builder()
                .http_status_as_error(false)
                .max_redirects(redirects)
                .max_redirects_will_error(false)
                .timeout_global(Some(TIMEOUT))
                .user_agent(USER_AGENT)
                .tls_config(
                    TlsConfig::builder()
                        .root_certs(RootCerts::PlatformVerifier)
                        .build(),
                )
                .build()
                .new_agent()
        };
        Self {
            follow: agent(10),
            stay: agent(0),
        }
    }
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}

impl Fetch for Client {
    fn fetch(&self, method: &str, url: &str, follow_redirects: bool) -> Result<Response, String> {
        let agent = if follow_redirects {
            &self.follow
        } else {
            &self.stay
        };
        let request = ureq::http::Request::builder()
            .method(method)
            .uri(url)
            .header(SYNTHETIC_HEADER.0, SYNTHETIC_HEADER.1)
            .body(())
            .map_err(|e| format!("bad request {method} {url}: {e}"))?;
        let start = Instant::now();
        let mut response = agent
            .run(request)
            .map_err(|e| format!("{method} {url}: {e}"))?;
        let status = response.status().as_u16();
        let headers = response
            .headers()
            .iter()
            .map(|(name, value)| {
                (
                    name.as_str().to_ascii_lowercase(),
                    String::from_utf8_lossy(value.as_bytes()).into_owned(),
                )
            })
            .collect();
        // A HEAD reply never has a body (RFC 9110, 9.3.2), even when its
        // headers describe a compressed one, and decoding nothing as gzip
        // fails, so don't read one.
        let body = if method.eq_ignore_ascii_case("HEAD") {
            Vec::new()
        } else {
            response
                .body_mut()
                .with_config()
                .limit(MAX_BODY)
                .read_to_vec()
                .map_err(|e| format!("{method} {url}: reading the body: {e}"))?
        };
        let elapsed_ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
        Ok(Response {
            status,
            headers,
            body,
            elapsed_ms,
        })
    }
}

/// What an `http` eval expects, with the defaults filled in.
#[derive(Debug, Clone, PartialEq)]
pub struct Expect {
    pub method: String,
    pub url: String,
    pub status: u16,
    /// Name in lower case, and the text its value must contain.
    pub header: Option<(String, String)>,
    pub body_contains: Option<String>,
    pub asset_contains: Option<String>,
    pub max_ms: Option<u64>,
    /// A JSON key, and how many hours old its times may be.
    pub fresh: Option<(String, u64)>,
}

impl Expect {
    /// The request an `http` eval makes. `Err` says why it can't be made:
    /// the eval isn't an `http` one, or it has a `path` and no deploy URL
    /// was given.
    pub fn from_kind(kind: &Kind, deploy_url: Option<&str>) -> Result<Self, String> {
        let Kind::Http {
            url,
            path,
            method,
            status,
            header,
            body_contains,
            asset_contains,
            max_ms,
            fresh_key,
            max_age_hours,
            ..
        } = kind
        else {
            return Err(format!("not an http eval: {}", kind.name()));
        };
        let url = match (url, path) {
            (Some(url), _) => url.clone(),
            (None, Some(path)) => match deploy_url {
                Some(base) => format!("{}{path}", base.trim_end_matches('/')),
                None => return Err(format!("no DEPLOY_URL to join `{path}` to")),
            },
            (None, None) => return Err("an http eval needs url or path".into()),
        };
        let header = header.as_ref().and_then(|h| {
            h.split_once(':')
                .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_string()))
        });
        Ok(Self {
            method: method.clone().unwrap_or_else(|| "GET".into()),
            url,
            status: status.unwrap_or(200),
            header,
            body_contains: body_contains.clone(),
            asset_contains: asset_contains.clone(),
            max_ms: *max_ms,
            fresh: fresh_key.clone().zip(*max_age_hours),
        })
    }

    /// The eval expects a redirect, so the client must not follow it.
    pub fn follows_redirects(&self) -> bool {
        !(300..400).contains(&self.status)
    }

    /// `max_ms` as a result's threshold.
    pub fn threshold(&self) -> Option<String> {
        self.max_ms.map(|ms| format!("<= {ms}"))
    }

    /// Checks one response: `Pass`, or `Fail` with every check that missed.
    pub fn judge(&self, response: &Response) -> (ResultStatus, String) {
        self.judge_at(response, Utc::now())
    }

    /// [`Expect::judge`], with `now` for the `fresh_key` check.
    pub fn judge_at(&self, response: &Response, now: DateTime<Utc>) -> (ResultStatus, String) {
        let mut misses = Vec::new();
        if response.status != self.status {
            misses.push(format!(
                "status {} (expected {})",
                response.status, self.status
            ));
        }
        if let Some((name, want)) = &self.header {
            let values: Vec<&str> = response
                .headers
                .iter()
                .filter(|(n, _)| n == name)
                .map(|(_, v)| v.as_str())
                .collect();
            let want_lower = want.to_ascii_lowercase();
            if values.is_empty() {
                misses.push(format!("no `{name}` header"));
            } else if !values
                .iter()
                .any(|v| v.to_ascii_lowercase().contains(&want_lower))
            {
                misses.push(format!(
                    "`{name}: {}` (expected it to contain `{want}`)",
                    values.join(", ")
                ));
            }
        }
        if let Some(needle) = &self.body_contains
            && !contains(&response.body, needle.as_bytes())
        {
            misses.push(format!(
                "body ({} bytes) doesn't contain `{needle}`",
                response.body.len()
            ));
        }
        if let Some((key, hours)) = &self.fresh
            && let Err(miss) = fresh(&response.body, key, *hours, now)
        {
            misses.push(miss);
        }
        if let Some(max) = self.max_ms
            && response.elapsed_ms > max
        {
            misses.push(format!("took {} ms (limit {max} ms)", response.elapsed_ms));
        }
        let what = format!("{} {}", self.method, self.url);
        if misses.is_empty() {
            (
                ResultStatus::Pass,
                format!("{what}: {} in {} ms", response.status, response.elapsed_ms),
            )
        } else {
            (ResultStatus::Fail, format!("{what}: {}", misses.join("; ")))
        }
    }
}

/// How hard to try before calling an eval failed. A fresh deploy can take a
/// few seconds to reach every edge, so a miss is retried.
#[derive(Debug, Clone, Copy)]
pub struct Retry {
    pub attempts: u32,
    pub delay: Duration,
}

impl Default for Retry {
    fn default() -> Self {
        Self {
            attempts: 3,
            delay: Duration::from_secs(5),
        }
    }
}

/// The outcome of one `http` eval.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub status: ResultStatus,
    pub note: String,
    /// The last response's time in milliseconds, when one came back.
    pub value: Option<f64>,
    pub threshold: Option<String>,
}

/// Runs one `http` eval, retrying a miss up to `retry.attempts` times. A
/// site that never answers fails: from outside, a down site and a broken
/// one look the same. An eval that can't be run at all (no deploy URL)
/// is an `error`.
pub fn run(kind: &Kind, deploy_url: Option<&str>, fetch: &dyn Fetch, retry: Retry) -> Outcome {
    let expect = match Expect::from_kind(kind, deploy_url) {
        Ok(expect) => expect,
        Err(why) => {
            return Outcome {
                status: ResultStatus::Error,
                note: why,
                value: None,
                threshold: None,
            };
        }
    };
    let attempts = retry.attempts.max(1);
    let mut last = None;
    for attempt in 1..=attempts {
        if attempt > 1 {
            std::thread::sleep(retry.delay);
        }
        let (status, mut note, value) =
            match fetch.fetch(&expect.method, &expect.url, expect.follows_redirects()) {
                Ok(response) => {
                    let (mut status, mut note) = expect.judge(&response);
                    if status == ResultStatus::Pass
                        && let Some(needle) = &expect.asset_contains
                        && let Err(miss) = check_assets(&expect.url, &response.body, needle, fetch)
                    {
                        status = ResultStatus::Fail;
                        note = format!("{} {}: {miss}", expect.method, expect.url);
                    }
                    #[allow(clippy::cast_precision_loss)]
                    let ms = response.elapsed_ms as f64;
                    (status, note, Some(ms))
                }
                Err(why) => (ResultStatus::Fail, format!("no response: {why}"), None),
            };
        if attempt > 1 {
            note.push_str(&format!(" (attempt {attempt} of {attempts})"));
        }
        let done = status == ResultStatus::Pass;
        last = Some(Outcome {
            status,
            note,
            value,
            threshold: expect.threshold(),
        });
        if done {
            break;
        }
    }
    last.unwrap_or(Outcome {
        status: ResultStatus::Error,
        note: "no attempt was made".into(),
        value: None,
        threshold: None,
    })
}

/// Fetches every same-origin asset `page` names, and the wasm modules
/// its scripts load, and checks that each answers 200 and that one of them
/// contains `needle`. `Err` says what missed.
fn check_assets(
    page_url: &str,
    page: &[u8],
    needle: &str,
    fetch: &dyn Fetch,
) -> Result<(), String> {
    let mut assets = page_assets(page_url, &String::from_utf8_lossy(page));
    if assets.is_empty() {
        return Err("the page names no same-origin script, stylesheet or wasm".into());
    }
    let mut misses = Vec::new();
    let mut found = false;
    let mut next = 0;
    while let Some(asset) = assets.get(next).cloned() {
        next += 1;
        match fetch.fetch("GET", &asset, true) {
            Ok(response) if response.status == 200 => {
                found = found || contains(&response.body, needle.as_bytes());
                let path = asset.split(['?', '#']).next().unwrap_or("");
                if path.ends_with(".js") || path.ends_with(".mjs") {
                    for wasm in wasm_paths(&asset, &String::from_utf8_lossy(&response.body)) {
                        if !assets.contains(&wasm) {
                            assets.push(wasm);
                        }
                    }
                }
            }
            Ok(response) => misses.push(format!("asset {asset}: status {}", response.status)),
            Err(why) => misses.push(format!("asset {asset}: no response: {why}")),
        }
    }
    if !found {
        misses.push(format!(
            "none of its {} assets contains `{needle}`",
            assets.len()
        ));
    }
    if misses.is_empty() {
        Ok(())
    } else {
        Err(misses.join("; "))
    }
}

/// The same-origin assets an HTML page loads: `src` of `<script>` tags,
/// `href` of stylesheet, preload and modulepreload `<link>` tags, and the
/// wasm paths in [`wasm_paths`]. Each is an absolute URL, in the order
/// first named, without duplicates.
pub fn page_assets(page_url: &str, html: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut add = |url: String| {
        if !found.contains(&url) {
            found.push(url);
        }
    };
    let lower = html.to_ascii_lowercase();
    let mut rest = 0;
    while let Some(start) = lower[rest..].find('<').map(|i| rest + i) {
        let end = lower[start..].find('>').map_or(lower.len(), |i| start + i);
        let tag = &html[start..end];
        let tag_lower = &lower[start..end];
        let reference = if tag_lower.starts_with("<script") {
            attribute(tag, "src")
        } else if tag_lower.starts_with("<link")
            && attribute(tag, "rel").is_some_and(|rel| {
                rel.split_ascii_whitespace().any(|r| {
                    matches!(
                        r.to_ascii_lowercase().as_str(),
                        "stylesheet" | "preload" | "modulepreload"
                    )
                })
            })
        {
            attribute(tag, "href")
        } else {
            None
        };
        if let Some(url) = reference.and_then(|r| resolve(page_url, r)) {
            add(url);
        }
        rest = end.max(start + 1);
    }
    for url in wasm_paths(page_url, html) {
        add(url);
    }
    found
}

/// Quoted absolute `.wasm` paths in a page or script, such as the one a
/// wasm-bindgen loader passes to `init`, as same-origin URLs. Bare relative
/// names (`"web_bg.wasm"`) are a loader's unused default, so they're left
/// out.
fn wasm_paths(base_url: &str, text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for quote in ['"', '\''] {
        for piece in text.split(quote).skip(1).step_by(2) {
            let absolute = piece.starts_with('/') || piece.contains("://");
            if absolute
                && piece.ends_with(".wasm")
                && !piece.contains(char::is_whitespace)
                && let Some(url) = resolve(base_url, piece)
                && !found.contains(&url)
            {
                found.push(url);
            }
        }
    }
    found
}

/// The value of attribute `name` in one tag's text (`<link rel=x href="y"`).
fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find(name).map(|i| from + i) {
        from = i + name.len();
        let before = lower[..i].chars().next_back();
        if !before.is_some_and(char::is_whitespace) {
            continue;
        }
        let after = lower[from..].trim_start();
        let Some(value) = after.strip_prefix('=') else {
            continue;
        };
        let value_start = tag.len() - value.trim_start().len();
        let value = &tag[value_start..];
        return Some(match value.chars().next() {
            Some(q @ ('"' | '\'')) => value[1..].split(q).next().unwrap_or(""),
            _ => value.split_whitespace().next().unwrap_or(""),
        });
    }
    None
}

/// `reference` as an absolute URL on `page_url`'s origin, or `None` when it
/// points at another origin or isn't a fetchable URL (`data:`, empty).
fn resolve(page_url: &str, reference: &str) -> Option<String> {
    let reference = reference.trim();
    let (scheme, after) = page_url.split_once("://")?;
    let host_end = after.find(['/', '?', '#']).unwrap_or(after.len());
    let host = &after[..host_end];
    let origin = format!("{scheme}://{host}");
    let path = if reference.is_empty() || reference.starts_with('#') {
        return None;
    } else if let Some(other) = reference.strip_prefix("//") {
        other
            .strip_prefix(host)
            .filter(|p| p.starts_with('/'))?
            .to_string()
    } else if reference.starts_with('/') {
        reference.to_string()
    } else if reference.contains(':') {
        // Another scheme, or an absolute URL: only this origin's are kept.
        reference
            .strip_prefix(&origin)
            .filter(|p| p.starts_with('/'))?
            .to_string()
    } else {
        let page_path = after[host_end..].split(['?', '#']).next().unwrap_or("");
        let dir = page_path.rfind('/').map_or("/", |i| &page_path[..=i]);
        format!("{dir}{reference}")
    };
    Some(normalize(&origin, &path))
}

/// Joins `origin` and `path`, dropping `.` segments and applying `..`.
fn normalize(origin: &str, path: &str) -> String {
    let (path, query) = match path.find(['?', '#']) {
        Some(i) => (&path[..i], &path[i..]),
        None => (path, ""),
    };
    let mut segments: Vec<&str> = Vec::new();
    let parts: Vec<&str> = path.split('/').skip(1).collect();
    for (i, part) in parts.iter().enumerate() {
        match *part {
            "." => {}
            ".." => {
                segments.pop();
            }
            "" if i + 1 < parts.len() => {}
            other => segments.push(other),
        }
    }
    let query = query.split('#').next().unwrap_or("");
    format!("{origin}/{}{query}", segments.join("/"))
}

/// Checks that every value of `key` in the JSON `body`, at any depth, is an
/// RFC 3339 time at most `hours` before `now`. `Err` says what missed.
fn fresh(body: &[u8], key: &str, hours: u64, now: DateTime<Utc>) -> Result<(), String> {
    let json: serde_json::Value =
        serde_json::from_slice(body).map_err(|e| format!("body is not JSON ({e})"))?;
    let mut values = Vec::new();
    collect(&json, key, &mut values);
    if values.is_empty() {
        return Err(format!("body has no `{key}`"));
    }
    let limit = chrono::Duration::hours(i64::try_from(hours).unwrap_or(i64::MAX / 3600));
    let mut misses = Vec::new();
    for value in values {
        match value.as_str().map(DateTime::parse_from_rfc3339) {
            Some(Ok(time)) => {
                let age = now.signed_duration_since(time.with_timezone(&Utc));
                if age > limit {
                    misses.push(format!(
                        "`{key}` {} is {} hours old (limit {hours})",
                        value.as_str().unwrap_or_default(),
                        age.num_hours()
                    ));
                }
            }
            _ => misses.push(format!("`{key}` {value} is not an RFC 3339 time")),
        }
    }
    if misses.is_empty() {
        Ok(())
    } else {
        Err(misses.join("; "))
    }
}

/// Every value of `key` in `json`, at any depth.
fn collect<'a>(json: &'a serde_json::Value, key: &str, found: &mut Vec<&'a serde_json::Value>) {
    match json {
        serde_json::Value::Object(map) => {
            for (name, value) in map {
                if name == key {
                    found.push(value);
                }
                collect(value, key, found);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                collect(item, key, found);
            }
        }
        _ => {}
    }
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    needle.is_empty() || haystack.windows(needle.len()).any(|w| w == needle)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    use super::*;

    fn http(fields: &str) -> Kind {
        let text = format!(
            "prefix = \"COOK\"\n[[eval]]\nid = \"e\"\nrequirement = \"COOK-001\"\nstages = [\"cd\"]\nkind = \"http\"\n{fields}"
        );
        match evals_model::parse_evals(&text) {
            Ok(mut file) => file.evals.remove(0).kind,
            Err(errors) => panic!("{errors:?}"),
        }
    }

    fn ok_page(body: &str) -> Response {
        Response {
            status: 200,
            headers: vec![("content-type".into(), "text/html; charset=utf-8".into())],
            body: body.as_bytes().to_vec(),
            elapsed_ms: 120,
        }
    }

    /// Answers each request with the next canned response, and records it.
    struct Canned {
        answers: RefCell<Vec<Result<Response, String>>>,
        asked: RefCell<Vec<(String, String, bool)>>,
    }

    impl Canned {
        fn new(answers: Vec<Result<Response, String>>) -> Self {
            Self {
                answers: RefCell::new(answers),
                asked: RefCell::new(Vec::new()),
            }
        }
    }

    impl Fetch for Canned {
        fn fetch(&self, method: &str, url: &str, follow: bool) -> Result<Response, String> {
            self.asked
                .borrow_mut()
                .push((method.into(), url.into(), follow));
            let mut answers = self.answers.borrow_mut();
            if answers.is_empty() {
                Err("no more answers".into())
            } else {
                answers.remove(0)
            }
        }
    }

    const NOW: Retry = Retry {
        attempts: 3,
        delay: Duration::ZERO,
    };

    #[test]
    fn a_path_is_joined_to_the_deploy_url() -> Result<(), String> {
        let expect = Expect::from_kind(
            &http("path = \"/recipe/1\""),
            Some("https://jimhillr-cookbook.pages.dev/"),
        )?;
        assert_eq!(expect.url, "https://jimhillr-cookbook.pages.dev/recipe/1");
        assert_eq!(expect.method, "GET");
        assert_eq!(expect.status, 200);
        assert!(expect.follows_redirects());

        let expect = Expect::from_kind(&http("url = \"https://example.com/x\""), None)?;
        assert_eq!(expect.url, "https://example.com/x");

        let expect = Expect::from_kind(&http("path = \"/old\"\nstatus = 301"), Some("https://a"))?;
        assert!(!expect.follows_redirects());
        Ok(())
    }

    #[test]
    fn a_path_without_a_deploy_url_is_an_error() {
        let outcome = run(&http("path = \"/\""), None, &Canned::new(vec![]), NOW);
        assert_eq!(outcome.status, ResultStatus::Error);
        assert_eq!(outcome.note, "no DEPLOY_URL to join `/` to");
    }

    #[test]
    fn passes_when_every_check_holds() -> Result<(), String> {
        let expect = Expect::from_kind(
            &http(
                "path = \"/\"\nheader = \"Content-Type: TEXT/HTML\"\nbody_contains = \"Cookbook\"\nmax_ms = 500",
            ),
            Some("https://a"),
        )?;
        assert_eq!(
            expect.judge(&ok_page("<h1>Cookbook</h1>")),
            (ResultStatus::Pass, "GET https://a/: 200 in 120 ms".into())
        );
        assert_eq!(expect.threshold().as_deref(), Some("<= 500"));
        Ok(())
    }

    #[test]
    fn names_every_check_that_missed() -> Result<(), String> {
        let expect = Expect::from_kind(
            &http(
                "path = \"/deck.pdf\"\nheader = \"content-type: application/pdf\"\nbody_contains = \"%PDF\"\nmax_ms = 100",
            ),
            Some("https://a"),
        )?;
        let mut response = ok_page("Not found");
        response.status = 404;
        let (status, note) = expect.judge(&response);
        assert_eq!(status, ResultStatus::Fail);
        assert_eq!(
            note,
            "GET https://a/deck.pdf: status 404 (expected 200); \
             `content-type: text/html; charset=utf-8` (expected it to contain `application/pdf`); \
             body (9 bytes) doesn't contain `%PDF`; took 120 ms (limit 100 ms)"
        );

        response.headers.clear();
        let (_, note) = expect.judge(&response);
        assert!(note.contains("no `content-type` header"), "{note}");
        Ok(())
    }

    /// A release as the GitHub API returns it, cut down.
    const RELEASE: &str = r#"{"tag_name":"x-nightly","updated_at":"2026-12-04T19:50:02Z",
"assets":[{"name":"x.zip","updated_at":"2026-12-04T19:49:40Z"},
{"name":"x.apk","updated_at":"2026-12-01T10:00:00Z"}]}"#;

    fn at(time: &str) -> Result<DateTime<Utc>, String> {
        DateTime::parse_from_rfc3339(time)
            .map(|t| t.with_timezone(&Utc))
            .map_err(|e| e.to_string())
    }

    #[test]
    fn fresh_key_checks_every_time_in_a_json_body() -> Result<(), String> {
        let expect = Expect::from_kind(
            &http("url = \"https://api/r\"\nfresh_key = \"updated_at\"\nmax_age_hours = 48"),
            None,
        )?;
        let response = ok_page(RELEASE);
        let (status, note) = expect.judge_at(&response, at("2026-12-02T12:00:00Z")?);
        assert_eq!(status, ResultStatus::Pass, "{note}");

        let (status, note) = expect.judge_at(&response, at("2026-12-05T12:00:00Z")?);
        assert_eq!(status, ResultStatus::Fail);
        assert_eq!(
            note,
            "GET https://api/r: `updated_at` 2026-12-01T10:00:00Z is 98 hours old (limit 48)"
        );
        Ok(())
    }

    #[test]
    fn fresh_key_fails_without_json_or_the_key() -> Result<(), String> {
        let expect = Expect::from_kind(
            &http("url = \"https://api/r\"\nfresh_key = \"published\"\nmax_age_hours = 1"),
            None,
        )?;
        let now = at("2026-12-05T12:00:00Z")?;
        let (_, note) = expect.judge_at(&ok_page(RELEASE), now);
        assert!(note.ends_with("body has no `published`"), "{note}");
        let (_, note) = expect.judge_at(&ok_page("<html>"), now);
        assert!(note.contains("body is not JSON"), "{note}");
        let (_, note) = expect.judge_at(&ok_page(r#"{"published":"last night"}"#), now);
        assert!(
            note.ends_with("`published` \"last night\" is not an RFC 3339 time"),
            "{note}"
        );
        Ok(())
    }

    #[test]
    fn a_binary_body_is_searched_as_bytes() -> Result<(), String> {
        let expect = Expect::from_kind(
            &http("path = \"/\"\nbody_contains = \"%PDF\""),
            Some("https://a"),
        )?;
        let mut response = ok_page("");
        response.body = b"%PDF-1.7\n\xff\xfe\x00binary".to_vec();
        assert_eq!(expect.judge(&response).0, ResultStatus::Pass);
        Ok(())
    }

    #[test]
    fn a_miss_is_retried_until_it_passes() {
        let mut stale = ok_page("old build");
        stale.status = 404;
        let fetch = Canned::new(vec![
            Err("connection refused".into()),
            Ok(stale),
            Ok(ok_page("Cookbook")),
        ]);
        let outcome = run(
            &http("path = \"/\"\nbody_contains = \"Cookbook\""),
            Some("https://a"),
            &fetch,
            NOW,
        );
        assert_eq!(outcome.status, ResultStatus::Pass);
        assert_eq!(
            outcome.note,
            "GET https://a/: 200 in 120 ms (attempt 3 of 3)"
        );
        assert_eq!(outcome.value, Some(120.0));
        assert_eq!(fetch.asked.borrow().len(), 3);
    }

    #[test]
    fn a_site_that_never_answers_fails() {
        let fetch = Canned::new(vec![Err("timed out".into()), Err("timed out".into())]);
        let retry = Retry {
            attempts: 2,
            delay: Duration::ZERO,
        };
        let outcome = run(&http("path = \"/\""), Some("https://a"), &fetch, retry);
        assert_eq!(outcome.status, ResultStatus::Fail);
        assert_eq!(outcome.note, "no response: timed out (attempt 2 of 2)");
        assert_eq!(outcome.value, None);
    }

    #[test]
    fn a_pass_is_not_retried() {
        let fetch = Canned::new(vec![Ok(ok_page("")), Ok(ok_page(""))]);
        let outcome = run(
            &http("url = \"https://a/\"\nmethod = \"HEAD\""),
            None,
            &fetch,
            NOW,
        );
        assert_eq!(outcome.status, ResultStatus::Pass);
        assert_eq!(
            *fetch.asked.borrow(),
            vec![("HEAD".to_string(), "https://a/".to_string(), true)]
        );
    }

    /// The shell `dx bundle` writes: a preload and a module script, whose
    /// loader names the hashed wasm.
    const DX_SHELL: &str = r#"<!DOCTYPE html><html><head><title>Cookbook</title>
<link rel="preload" as="script" href="/./assets/web-dxh1.js" crossorigin>
<link rel="icon" href="/favicon.ico"></head><body><div id="main"></div>
<script type="module" async src="/./assets/web-dxh1.js"></script></body></html>"#;

    const DX_LOADER: &str = r#"if(m===undefined){m=new URL("web_bg.wasm",import.meta.url);}
__wbg_init({module_or_path:"/./assets/web_bg-dxh2.wasm"})"#;

    #[test]
    fn finds_the_assets_a_page_loads() {
        assert_eq!(
            page_assets("https://a/recipe/1", DX_SHELL),
            vec!["https://a/assets/web-dxh1.js"]
        );
        let html = r#"<link rel=stylesheet href=style.css><link REL="modulepreload" href='../m.js'>
<script>init('/pkg/app_bg.wasm')</script><script src="https://cdn.example/x.js"></script>
<script src="https://a/same.js?v=1"></script><script src="//a/proto.js"></script>
<img src="/logo.png"><script src="data:text/javascript,1"></script>"#;
        assert_eq!(
            page_assets("https://a/docs/page", html),
            vec![
                "https://a/docs/style.css",
                "https://a/m.js",
                "https://a/same.js?v=1",
                "https://a/proto.js",
                "https://a/pkg/app_bg.wasm",
            ]
        );
    }

    #[test]
    fn checks_the_wasm_a_client_rendered_page_ships() {
        let wasm = Response {
            body: b"\0asm...New Year's Day Celebration Pancakes...".to_vec(),
            ..ok_page("")
        };
        let fetch = Canned::new(vec![
            Ok(ok_page(DX_SHELL)),
            Ok(ok_page(DX_LOADER)),
            Ok(wasm),
        ]);
        let outcome = run(
            &http("path = \"/recipe/1\"\nasset_contains = \"Celebration Pancakes\""),
            Some("https://a"),
            &fetch,
            NOW,
        );
        assert_eq!(outcome.status, ResultStatus::Pass, "{}", outcome.note);
        let asked: Vec<String> = fetch.asked.borrow().iter().map(|a| a.1.clone()).collect();
        assert_eq!(
            asked,
            vec![
                "https://a/recipe/1",
                "https://a/assets/web-dxh1.js",
                "https://a/assets/web_bg-dxh2.wasm",
            ]
        );
    }

    #[test]
    fn a_missing_asset_or_missing_content_fails() {
        let mut gone = ok_page("not found");
        gone.status = 404;
        let fetch = Canned::new(vec![
            Ok(ok_page(DX_SHELL)),
            Ok(ok_page(DX_LOADER)),
            Ok(gone),
        ]);
        let retry = Retry {
            attempts: 1,
            delay: Duration::ZERO,
        };
        let kind = http("path = \"/\"\nasset_contains = \"Pancakes\"");
        let outcome = run(&kind, Some("https://a"), &fetch, retry);
        assert_eq!(outcome.status, ResultStatus::Fail);
        assert_eq!(
            outcome.note,
            "GET https://a/: asset https://a/assets/web_bg-dxh2.wasm: status 404; \
             none of its 2 assets contains `Pancakes`"
        );

        let fetch = Canned::new(vec![Ok(ok_page("<p>maintenance</p>"))]);
        let outcome = run(&kind, Some("https://a"), &fetch, retry);
        assert_eq!(
            outcome.note,
            "GET https://a/: the page names no same-origin script, stylesheet or wasm"
        );
    }

    #[test]
    fn assets_are_not_fetched_when_the_page_itself_fails() {
        let mut down = ok_page("");
        down.status = 503;
        let fetch = Canned::new(vec![Ok(down)]);
        let retry = Retry {
            attempts: 1,
            delay: Duration::ZERO,
        };
        let outcome = run(
            &http("path = \"/\"\nasset_contains = \"x\""),
            Some("https://a"),
            &fetch,
            retry,
        );
        assert_eq!(outcome.note, "GET https://a/: status 503 (expected 200)");
        assert_eq!(fetch.asked.borrow().len(), 1);
    }

    /// Serves one canned HTTP/1.1 reply per connection on localhost and
    /// returns the base URL.
    fn serve(replies: Vec<&'static str>) -> std::io::Result<String> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let base = format!("http://{}", listener.local_addr()?);
        std::thread::spawn(move || {
            for reply in replies {
                let Ok((mut stream, _)) = listener.accept() else {
                    return;
                };
                let mut reader = BufReader::new(match stream.try_clone() {
                    Ok(s) => s,
                    Err(_) => return,
                });
                let mut line = String::new();
                while reader.read_line(&mut line).is_ok_and(|n| n > 2) {
                    line.clear();
                }
                let _ = stream.write_all(reply.as_bytes());
            }
        });
        Ok(base)
    }

    /// Answers one request with 200 and returns the request's header lines,
    /// lower-cased, once it has been read.
    fn capture() -> std::io::Result<(String, std::sync::mpsc::Receiver<Vec<String>>)> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let base = format!("http://{}", listener.local_addr()?);
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let mut reader = BufReader::new(match stream.try_clone() {
                Ok(s) => s,
                Err(_) => return,
            });
            let mut lines = Vec::new();
            let mut line = String::new();
            while reader.read_line(&mut line).is_ok_and(|n| n > 2) {
                lines.push(line.trim_end().to_ascii_lowercase());
                line.clear();
            }
            let _ = stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            let _ = send.send(lines);
        });
        Ok((base, receive))
    }

    #[test]
    fn the_client_says_it_is_synthetic() -> anyhow::Result<()> {
        let (base, request) = capture()?;
        Client::new()
            .fetch("GET", &format!("{base}/"), true)
            .map_err(anyhow::Error::msg)?;
        let lines = request.recv_timeout(Duration::from_secs(10))?;
        assert!(
            lines.contains(&"x-jimhillr-synthetic: 1".to_string()),
            "{lines:?}"
        );
        assert!(
            lines
                .iter()
                .any(|l| l.starts_with("user-agent: ") && l.contains("jimhillr-evals")),
            "{lines:?}"
        );
        Ok(())
    }

    #[test]
    fn the_client_reads_a_real_response() -> anyhow::Result<()> {
        let base = serve(vec![
            "HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\nX-Evals: yes\r\nContent-Length: 4\r\nConnection: close\r\n\r\nnope",
        ])?;
        let response = Client::new()
            .fetch("GET", &format!("{base}/missing"), true)
            .map_err(anyhow::Error::msg)?;
        assert_eq!(response.status, 404);
        assert_eq!(response.body, b"nope");
        assert!(response.headers.contains(&("x-evals".into(), "yes".into())));
        Ok(())
    }

    /// A HEAD reply has no body, even when its headers describe a
    /// compressed one. Cloudflare Pages answers `HEAD /game_bg.wasm` like
    /// this, and reading the empty body as gzip failed every run of
    /// controlled_chaos's `live-game-wasm` eval.
    #[test]
    fn the_client_reads_no_body_from_a_head_reply() -> anyhow::Result<()> {
        let base = serve(vec![
            "HTTP/1.1 200 OK\r\nContent-Type: application/wasm\r\nContent-Encoding: gzip\r\nContent-Length: 1234\r\nConnection: close\r\n\r\n",
        ])?;
        let response = Client::new()
            .fetch("HEAD", &format!("{base}/game_bg.wasm"), true)
            .map_err(anyhow::Error::msg)?;
        assert_eq!(response.status, 200);
        assert!(response.body.is_empty());
        assert!(
            response
                .headers
                .contains(&("content-type".into(), "application/wasm".into()))
        );
        Ok(())
    }

    #[test]
    fn the_client_does_not_follow_a_redirect_the_eval_expects() -> anyhow::Result<()> {
        let base = serve(vec![
            "HTTP/1.1 301 Moved Permanently\r\nLocation: /new\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        ])?;
        let outcome = run(
            &http("path = \"/old\"\nstatus = 301\nheader = \"location: /new\""),
            Some(&base),
            &Client::new(),
            NOW,
        );
        assert_eq!(outcome.status, ResultStatus::Pass, "{}", outcome.note);
        Ok(())
    }

    #[test]
    fn the_client_reports_a_refused_connection() -> anyhow::Result<()> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let base = format!("http://{}", listener.local_addr()?);
        drop(listener);
        let retry = Retry {
            attempts: 1,
            delay: Duration::ZERO,
        };
        let outcome = run(&http("path = \"/\""), Some(&base), &Client::new(), retry);
        assert_eq!(outcome.status, ResultStatus::Fail);
        assert!(
            outcome
                .note
                .starts_with("no response: GET http://127.0.0.1:"),
            "{}",
            outcome.note
        );
        Ok(())
    }
}
