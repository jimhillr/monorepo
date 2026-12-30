//! Check the live site after a deploy: the `cd` evals of PSYE-001 and
//! PSYE-003 (`../docs/requirements.md`). Ignored, because they need the
//! deployed site; the `cd evals` step runs them (`LIVE_TESTS_DIR` in
//! `../mise.toml`), and so does the job runner every day, on that day's
//! checkout, which it names in `REPO_ROOT`. By hand:
//!
//! ```bash
//! BASE_URL=https://psy-ents.jimhillr.com cargo test --test live -- --ignored
//! ```

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use psy_ents_site::SITE_URL;
use psy_ents_site::books::{self, Book};
use psy_ents_site::pack::PAGES;

/// Marks our own requests (the same marks the evals engine sends).
const USER_AGENT: &str = "jimhillr-evals/0.1 (synthetic check)";
/// A fresh deploy can take a moment to reach every edge.
const TRIES: u32 = 4;
/// How many books are checked at once.
const LANES: usize = 6;

/// One for every request, so 1,500 pictures don't make 1,500 connections.
#[expect(clippy::disallowed_types, reason = "reads our own live site")]
static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(30)))
        .user_agent(USER_AGENT)
        .build()
        .new_agent()
});

/// The status, the content type and the body at `path`.
#[expect(
    clippy::disallowed_methods,
    reason = "reads our own live site, at BASE_URL"
)]
fn get(path: &str) -> (u16, String, Vec<u8>) {
    let base = std::env::var("BASE_URL").unwrap_or_else(|_| SITE_URL.to_string());
    let mut reply = AGENT
        .get(format!("{}{path}", base.trim_end_matches('/')))
        .header("x-jimhillr-synthetic", "1")
        .call()
        .unwrap_or_else(|e| panic!("{path}: {e}"));
    let kind = reply.headers().get("content-type");
    let kind = kind.map(|k| String::from_utf8_lossy(k.as_bytes()).into_owned());
    let body = reply.body_mut().read_to_vec().unwrap();
    (reply.status().as_u16(), kind.unwrap_or_default(), body)
}

fn until_good(path: &str, good: impl Fn(&(u16, String, Vec<u8>)) -> bool) {
    for attempt in 1..=TRIES {
        let reply = get(path);
        if good(&reply) {
            return;
        }
        assert!(attempt < TRIES, "{path}: {} {}", reply.0, reply.1);
        std::thread::sleep(Duration::from_secs(5));
    }
}

/// This crate's folder in the checkout the site should match.
#[expect(clippy::disallowed_methods, reason = "REPO_ROOT names a folder")]
fn site() -> PathBuf {
    std::env::var_os("REPO_ROOT").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")),
        |repo| Path::new(&repo).join("psy_ents/site"),
    )
}

#[test]
#[ignore = "needs the deployed site"]
fn psye_001_live_every_picture_and_pdf_of_every_book_answers() {
    let books = books::load_all(&site()).unwrap();
    // One after the other, 1,500 pictures would take most of the three
    // minutes the daily run allows.
    std::thread::scope(|threads| {
        for lane in 0..LANES {
            let mine = books.iter().skip(lane).step_by(LANES);
            threads.spawn(move || mine.for_each(pictures_answer));
        }
    });
}

fn pictures_answer(book: &Book) {
    until_good(&book.path(), |(status, _, body)| {
        let html = String::from_utf8_lossy(body);
        *status == 200 && html.contains(&book.picture(1))
    });
    let pages = (1..=PAGES).map(|p| book.picture(p));
    for picture in pages.chain([book.cover()]) {
        until_good(&picture, |(status, kind, _)| {
            *status == 200 && kind == "image/webp"
        });
    }
    for file in &book.downloads {
        until_there(&file.path);
    }
}

/// Wait until a PDF answers, without bringing its 14 MB.
#[expect(
    clippy::disallowed_methods,
    reason = "reads our own live site, at BASE_URL"
)]
fn until_there(path: &str) {
    let base = std::env::var("BASE_URL").unwrap_or_else(|_| SITE_URL.to_string());
    for attempt in 1..=TRIES {
        let reply = AGENT
            .head(format!("{}{path}", base.trim_end_matches('/')))
            .header("x-jimhillr-synthetic", "1")
            .call()
            .unwrap_or_else(|e| panic!("{path}: {e}"));
        let kind = reply.headers().get("content-type");
        if reply.status() == 200 && kind.is_some_and(|k| k == "application/pdf") {
            return;
        }
        assert!(attempt < TRIES, "{path}: {}", reply.status());
        std::thread::sleep(Duration::from_secs(5));
    }
}

#[test]
#[ignore = "needs the deployed site"]
fn psye_003_live_copyright_names_this_year() {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    // The average year is close enough except in the first and last hours
    // of one, and a deploy a week keeps the line fresh.
    let year = 1970 + now.as_secs() / 31_556_952;
    until_good("/", |(status, _, body)| {
        let html = String::from_utf8_lossy(body);
        *status == 200 && html.contains(&format!("© {year} Jim Hill"))
    });
}
