//! Check the live site against what this checkout says it should be: the
//! `cd` evals of JIMH-001 to JIMH-011 (`../../docs/requirements.md`).
//!
//! Each test is ignored, because it needs the deployed site. The `cd evals`
//! step of `mise-projects.yml` runs them after every deploy of
//! `../www_worker` (`LIVE_TESTS_DIR` in its `mise.toml`), with `BASE_URL`
//! set to its `DEPLOY_URL`. By hand:
//!
//! ```bash
//! BASE_URL=https://www.jimhillr.com cargo test --test live -- --ignored
//! ```
//!
//! Between deploys the job runner runs them every day, built into its image
//! (`operate/job_runner/container/Dockerfile`), on that day's checkout, which
//! it names in `REPO_ROOT`.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

use design_system_copyright::{html, this_year};
use www::catalog::{self, Listing};
use www::pages::{self, Page};
use www::site::TRAINING_CRAWLERS;
use www::{SITE_URL, SPONSOR_URL};
use www_worker::edge;

/// Marks our own requests, so no app counts them as a visitor (the same
/// two marks the evals engine sends, `evals/cli/src/http.rs`).
const USER_AGENT: &str = "jimhillr-evals/0.1 (synthetic check)";
const SYNTHETIC_HEADER: (&str, &str) = ("x-jimhillr-synthetic", "1");

/// A fresh deploy can take a moment to reach every edge.
const TRIES: u32 = 4;
const PAUSE: Duration = Duration::from_secs(5);

/// The first load's budget (JIMH-009), before compression.
const MAX_FILES: usize = 30;
const MAX_BYTES: usize = 300_000;

type Check = Result<(), String>;

struct Reply {
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
    bytes: usize,
}

impl Reply {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

fn base() -> String {
    let url = std::env::var("BASE_URL").unwrap_or_else(|_| SITE_URL.to_string());
    url.trim_end_matches('/').to_string()
}

fn get(url: &str) -> Result<Reply, String> {
    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(30)))
        .user_agent(USER_AGENT)
        .build()
        .new_agent();
    let mut response = agent
        .get(url)
        .header(SYNTHETIC_HEADER.0, SYNTHETIC_HEADER.1)
        .call()
        .map_err(|e| format!("{url}: {e}"))?;
    let headers = response
        .headers()
        .iter()
        .map(|(n, v)| {
            let value = String::from_utf8_lossy(v.as_bytes()).into_owned();
            (n.to_string(), value)
        })
        .collect();
    let body = response
        .body_mut()
        .read_to_vec()
        .map_err(|e| format!("{url}: {e}"))?;
    Ok(Reply {
        status: response.status().as_u16(),
        headers,
        bytes: body.len(),
        body: String::from_utf8_lossy(&body).into_owned(),
    })
}

/// `path` on the live site, which must answer 200.
fn page(path: &str) -> Result<Reply, String> {
    let url = format!("{}{path}", base());
    let reply = get(&url)?;
    ensure(reply.status == 200, || {
        format!("{url} answered {}", reply.status)
    })?;
    Ok(reply)
}

fn ensure(holds: bool, why: impl FnOnce() -> String) -> Check {
    if holds { Ok(()) } else { Err(why()) }
}

/// Run `check` until it passes, up to [`TRIES`] times.
fn eventually(check: impl Fn() -> Check) {
    let mut last = String::new();
    for attempt in 1..=TRIES {
        match check() {
            Ok(()) => return,
            Err(why) => last = why,
        }
        if attempt < TRIES {
            sleep(PAUSE);
        }
    }
    panic!("{last}");
}

fn listings() -> Vec<Listing> {
    let repo = std::env::var_os("REPO_ROOT").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
        PathBuf::from,
    );
    catalog::load(&repo).expect("catalog loads")
}

/// The home page as this checkout builds it, with each flagged part in its
/// default state, for a visitor who isn't a previewer.
fn expected_home(listings: &[Listing]) -> String {
    let html = pages::document(Page::Home, listings, "");
    let states = edge::States::resolve(edge::FLAGS, &Ok(None));
    edge::page(&html, &states, false, this_year()).expect("rewrites")
}

/// Each app card's HTML, in page order.
fn cards(html: &str) -> Vec<&str> {
    html.split(r#"<li class="ds-card">"#)
        .skip(1)
        .map(|rest| rest.split("</li>").next().unwrap_or(rest))
        .collect()
}

/// The values of every `name="..."` attribute in `html`.
fn attributes(html: &str, name: &str) -> BTreeSet<String> {
    html.split(&format!(" {name}=\""))
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .map(|value| value.replace("&amp;", "&"))
        .collect()
}

/// Every file the browser loads to show `html`: styles, icons, pictures.
fn loaded(html: &str) -> BTreeSet<String> {
    let mut files = attributes(html, "src");
    for tag in html.split("<link ").skip(1) {
        let tag = format!(" {}", tag.split('>').next().unwrap_or(tag));
        let rel = attributes(&tag, "rel");
        if rel.contains("stylesheet") || rel.contains("icon") {
            files.extend(attributes(&tag, "href"));
        }
    }
    files
}

/// `link` as a whole URL, seen from the live site.
fn absolute(link: &str) -> String {
    if link.starts_with('/') {
        format!("{}{link}", base())
    } else {
        link.to_string()
    }
}

/// Every page a visitor can see; the last is any address that doesn't exist.
fn visitor_pages() -> Result<Vec<Reply>, String> {
    let missing = get(&format!("{}/no-such-page", base()))?;
    Ok(vec![page("/")?, page("/security")?, missing])
}

#[test]
#[ignore = "needs the deployed site"]
fn jimh_001_live_cards_match_every_app_and_its_stage() {
    let listings = listings();
    assert!(!listings.is_empty(), "no apps to list");
    let expected = expected_home(&listings);
    let expected = cards(&expected);
    for (card, listing) in expected.iter().zip(&listings) {
        let stage = format!(
            r#"data-stage="{}">{}<"#,
            listing.stage.slug(),
            listing.stage
        );
        assert!(card.contains(&stage), "{}: no {stage}", listing.project);
    }
    eventually(|| {
        let home = page("/")?;
        let live = cards(&home.body);
        ensure(live.len() == expected.len(), || {
            format!("{} cards, not {}", live.len(), expected.len())
        })?;
        for (live, expected) in live.iter().zip(&expected) {
            ensure(live == expected, || {
                format!("live card:\n{live}\nexpected:\n{expected}")
            })?;
        }
        Ok(())
    });
}

#[test]
#[ignore = "needs the deployed site"]
fn jimh_002_live_links_all_answer() {
    let listings = listings();
    eventually(|| {
        let mut links = BTreeSet::new();
        for path in ["/", "/security"] {
            let html = page(path)?.body;
            links.extend(attributes(&html, "href"));
            links.extend(attributes(&html, "src"));
        }
        let home = page("/")?.body;
        let ids = attributes(&home, "id");
        for link in links.iter().filter(|l| !l.starts_with("mailto:")) {
            let (target, part) = link.split_once('#').unwrap_or((link, ""));
            ensure(part.is_empty() || ids.contains(part), || {
                format!("{link}: the page has no part {part:?}")
            })?;
            if !target.is_empty() {
                let reply = get(&absolute(target))?;
                ensure(reply.status == 200, || {
                    format!("{link} answered {}", reply.status)
                })?;
            }
        }
        for entry in listings.iter().map(|l| &l.entry) {
            let Some(url) = &entry.url else { continue };
            ensure(links.contains(url), || format!("no link to {url}"))?;
            ensure(get(url)?.body.contains(&entry.name), || {
                format!("{url} doesn't say {:?}", entry.name)
            })?;
        }
        Ok(())
    });
}

#[test]
#[ignore = "needs the deployed site"]
fn jimh_003_live_pages_track_nobody() {
    eventually(|| {
        for reply in visitor_pages()? {
            let html = &reply.body;
            ensure(reply.header("set-cookie").is_none(), || {
                format!("sets a cookie: {:?}", reply.header("set-cookie"))
            })?;
            let scripts = html.matches("<script").count();
            let data = html
                .matches(r#"<script type="application/ld+json">"#)
                .count();
            ensure(scripts == data, || format!("runs a script:\n{html}"))?;
            for file in loaded(html) {
                ensure(file.starts_with('/') && !file.starts_with("//"), || {
                    format!("loads {file} from another site")
                })?;
            }
            let policy = reply.header("content-security-policy").unwrap_or_default();
            ensure(
                policy.contains("default-src 'none'") && !policy.contains("script-src"),
                || format!("the policy allows more than it should: {policy:?}"),
            )?;
        }
        Ok(())
    });
}

#[test]
#[ignore = "needs the deployed site"]
fn jimh_004_live_site_names_no_forge() {
    eventually(|| {
        let mut texts: Vec<String> = visitor_pages()?.into_iter().map(|r| r.body).collect();
        for path in ["/index.md", "/llms.txt"] {
            texts.push(page(path)?.body);
        }
        for text in &texts {
            for forge in ["github.com", "github.io", "gitlab.com"] {
                ensure(!text.to_lowercase().contains(forge), || {
                    format!("names {forge}:\n{text}")
                })?;
            }
        }
        Ok(())
    });
}

#[test]
#[ignore = "needs the deployed site"]
fn jimh_005_live_sponsor_links_only_when_open() {
    let open = edge::SPONSOR.default == edge::State::On;
    eventually(|| {
        let home = page("/")?.body;
        let links: Vec<String> = attributes(&home, "href")
            .into_iter()
            .filter(|l| l.starts_with(SPONSOR_URL))
            .collect();
        if !open {
            return ensure(
                links.is_empty() && !home.contains(r#"data-kind="sponsor""#),
                || format!("sponsoring isn't open, but the page has {links:?}"),
            );
        }
        ensure(!links.is_empty(), || "no sponsor links".to_string())?;
        for link in &links {
            let status = get(link)?.status;
            ensure(status == 200, || format!("{link} answered {status}"))?;
        }
        Ok(())
    });
}

#[test]
#[ignore = "needs the deployed site"]
fn jimh_007_live_site_is_readable_by_search_and_agents() {
    let listings = listings();
    eventually(|| {
        let sitemap = page("/sitemap.xml")?.body;
        for known in Page::ALL.into_iter().filter(|p| p.indexed()) {
            let url = format!("{SITE_URL}{}", known.path());
            ensure(sitemap.contains(&format!("<loc>{url}</loc>")), || {
                format!("the sitemap has no {url}")
            })?;
            let canonical = format!(r#"<link rel="canonical" href="{url}">"#);
            ensure(page(known.path())?.body.contains(&canonical), || {
                format!("{url} doesn't name itself")
            })?;
        }
        let robots = page("/robots.txt")?.body;
        for crawler in TRAINING_CRAWLERS {
            let rule = format!("User-agent: {crawler}\nDisallow: /\n");
            ensure(robots.contains(&rule), || format!("lets {crawler} in"))?;
        }
        ensure(robots.contains("User-agent: *\nAllow: /\n"), || {
            format!("keeps search engines out:\n{robots}")
        })?;
        let (index, llms) = (page("/index.md")?.body, page("/llms.txt")?.body);
        for entry in listings.iter().map(|l| &l.entry) {
            ensure(index.contains(&entry.name), || {
                format!("index.md has no {}", entry.name)
            })?;
            ensure(entry.url.is_none() || llms.contains(&entry.name), || {
                format!("llms.txt has no {}", entry.name)
            })?;
        }
        let missing = get(&format!("{}/no-such-page", base()))?;
        ensure(missing.status == 404, || {
            format!("a missing page answered {}", missing.status)
        })?;
        ensure(missing.body.contains("noindex"), || {
            "the 404 page asks to be listed".to_string()
        })
    });
}

#[test]
#[ignore = "needs the deployed site"]
fn jimh_009_live_first_load_is_small() {
    eventually(|| {
        let home = page("/")?;
        let files = loaded(&home.body);
        let mut bytes = home.bytes;
        for file in &files {
            bytes += page(file)?.bytes;
        }
        let count = files.len() + 1;
        println!("first load: {count} files, {bytes} bytes");
        ensure(count <= MAX_FILES && bytes <= MAX_BYTES, || {
            format!("{count} files and {bytes} bytes, over {MAX_FILES} or {MAX_BYTES}")
        })
    });
}

#[test]
#[ignore = "needs the deployed site"]
fn jimh_010_live_status_files_agree() {
    eventually(|| {
        for probe in www::site::PROBES {
            let body = page(&format!("/{probe}"))?.body;
            ensure(body.trim() == "ok", || format!("/{probe} says {body:?}"))?;
        }
        let json = |path: &str| -> Result<serde_json::Value, String> {
            serde_json::from_str(&page(path)?.body).map_err(|e| format!("{path}: {e}"))
        };
        let health = json("/healthz")?;
        ensure(health["status"] == "pass", || format!("/healthz: {health}"))?;
        let (version, info) = (json("/version.json")?, json("/infoz")?);
        let commit = version["commit"].as_str().unwrap_or_default();
        ensure(!commit.is_empty() && info["commit"] == commit, || {
            format!("/version.json says {commit:?}, /infoz {}", info["commit"])
        })
    });
}

#[test]
#[ignore = "needs the deployed site"]
fn jimh_011_live_copyright_names_this_year() {
    eventually(|| {
        let line = html(this_year());
        for reply in visitor_pages()? {
            ensure(reply.body.contains(&line), || {
                format!("no {line:?} on the page:\n{}", reply.body)
            })?;
        }
        Ok(())
    });
}
