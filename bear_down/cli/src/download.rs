//! Reading a URL, with a few more tries when the server fails for a moment.
//! One 503 from the host of nflverse's `games.csv` used to stop a whole
//! deploy.

use std::thread;
use std::time::Duration;

use anyhow::Context;
use reqwest::StatusCode;

/// How long to wait before each further try: four tries, seven seconds of
/// waiting at most.
const WAITS: [Duration; 3] = [
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(4),
];

/// What a URL answered.
#[derive(Debug)]
pub struct Download {
    pub text: String,
    /// The `Last-Modified` header, as sent.
    pub last_modified: Option<String>,
}

/// Whether `source` names a URL rather than a local file.
pub fn is_url(source: &str) -> bool {
    source.starts_with("http://") || source.starts_with("https://")
}

/// Downloads `url`, trying again after a failure that may pass.
pub fn get(url: &str) -> anyhow::Result<Download> {
    get_waiting(url, &WAITS)
}

/// [`get`] with one more try after each of `waits`.
fn get_waiting(url: &str, waits: &[Duration]) -> anyhow::Result<Download> {
    for wait in waits {
        match get_once(url) {
            Err(error) if may_pass(&error) => {
                eprintln!(
                    "bear_down: couldn't download {url}, trying again in {} s: {error}",
                    wait.as_secs()
                );
                thread::sleep(*wait);
            }
            answer => return answer.with_context(|| format!("couldn't download {url}")),
        }
    }
    get_once(url).with_context(|| format!("couldn't download {url}"))
}

fn get_once(url: &str) -> reqwest::Result<Download> {
    let response = reqwest::blocking::get(url)?.error_for_status()?;
    let last_modified = response
        .headers()
        .get(reqwest::header::LAST_MODIFIED)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);
    Ok(Download {
        text: response.text()?,
        last_modified,
    })
}

/// Whether trying again soon may work: the server is failing or busy, or the
/// connection broke. Not a refusal such as 404, and not a timeout, which
/// already took reqwest's 30 seconds.
fn may_pass(error: &reqwest::Error) -> bool {
    match error.status() {
        Some(status) => status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS,
        None => !error.is_timeout() && !error.is_builder(),
    }
}

#[cfg(test)]
mod tests;
