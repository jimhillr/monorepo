//! Runs the `site_files` binary as release does, on a copy of the web
//! app's `index.html`, and checks the files it leaves in the bundle.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use blue_eel_cloudflare::site::{ORIGIN, page_headers, pages};

/// A new empty bundle folder for one test.
fn bundle(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("blue-eel-site-files-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("making {}: {e}", dir.display()));
    dir
}

fn site_files<S: AsRef<std::ffi::OsStr>>(args: &[S]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_site_files"))
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("running site_files: {e}"))
}

fn read(path: &PathBuf) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()))
}

#[test]
fn it_writes_the_search_and_agent_files_and_a_page_per_route() {
    let dir = bundle("ok");
    fs::copy("../blue_eel/index.html", dir.join("index.html"))
        .unwrap_or_else(|e| panic!("copying index.html: {e}"));
    fs::write(dir.join("_headers"), "/*\n  X-Frame-Options: DENY\n")
        .unwrap_or_else(|e| panic!("writing _headers: {e}"));
    let out = site_files(&[dir.as_os_str(), "2026-12-09".as_ref()]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    assert!(read(&dir.join("robots.txt")).contains(&format!("Sitemap: {ORIGIN}/sitemap.xml")));
    assert!(read(&dir.join("sitemap.xml")).contains("<lastmod>2026-12-09</lastmod>"));
    assert!(read(&dir.join("llms.txt")).contains("Blue Eel"));
    let headers = read(&dir.join("_headers"));
    assert!(headers.starts_with("/*\n"), "the shared rules stay");
    assert!(
        headers.ends_with(&page_headers()),
        "each page's rules follow"
    );
    for route in pages::routes().map(|page| page.name) {
        let page = read(&dir.join(format!("{route}.html")));
        assert!(
            page.contains(&format!(
                "<link rel=\"canonical\" href=\"{ORIGIN}/{route}\">"
            )),
            "{route}"
        );
    }
    assert!(!read(&dir.join("404.html")).contains("rel=\"canonical\""));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn it_refuses_a_date_that_is_not_yyyy_mm_dd() {
    let dir = bundle("bad-date");
    for date in ["2026-1-09", "09-12-2026", "2026/12/09", "yesterday"] {
        let out = site_files(&[dir.as_os_str(), date.as_ref()]);
        assert!(!out.status.success(), "{date}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("is not YYYY-MM-DD"),
            "{date}"
        );
    }
    // Nothing was written.
    assert!(!dir.join("robots.txt").exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn it_fails_without_a_bundle_to_write_into() {
    let dir = bundle("empty");
    let out = site_files(&[dir.as_os_str(), "2026-12-09".as_ref()]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("site_files: "));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn it_says_how_to_run_it() {
    let out = site_files(&["only-one-argument"]);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr)
            .contains("usage: site_files <bundle folder> <lastmod YYYY-MM-DD>")
    );
}
