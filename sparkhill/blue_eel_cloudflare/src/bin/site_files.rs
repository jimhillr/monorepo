//! Writes the search and agent files and the route pages into the release
//! bundle: `site_files <bundle folder> <lastmod YYYY-MM-DD>`. Release runs it
//! after `dx bundle`, with the deployed commit's date.

use std::path::Path;
use std::process::ExitCode;
use std::{env, fs};

use blue_eel_cloudflare::site;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let [dir, lastmod] = args.as_slice() else {
        eprintln!("usage: site_files <bundle folder> <lastmod YYYY-MM-DD>");
        return ExitCode::FAILURE;
    };
    match write(Path::new(dir), lastmod) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("site_files: {e}");
            ExitCode::FAILURE
        }
    }
}

fn write(dir: &Path, lastmod: &str) -> Result<(), Box<dyn std::error::Error>> {
    let valid_date = lastmod.len() == 10
        && lastmod.bytes().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        });
    if !valid_date {
        return Err(format!("lastmod `{lastmod}` is not YYYY-MM-DD").into());
    }
    let index = fs::read_to_string(dir.join("index.html"))?;
    fs::write(dir.join("robots.txt"), site::robots())?;
    fs::write(dir.join("sitemap.xml"), site::sitemap(lastmod))?;
    fs::write(dir.join("llms.txt"), site::llms())?;
    for page in site::pages::routes() {
        fs::write(
            dir.join(format!("{}.html", page.name)),
            site::route_page(&index, page.name)?,
        )?;
    }
    let headers = dir.join("_headers");
    let shared = fs::read_to_string(&headers)?;
    fs::write(headers, shared + &site::page_headers())?;
    fs::write(dir.join("404.html"), site::not_found_page(&index)?)?;
    Ok(())
}
