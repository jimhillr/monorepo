//! Every ask the Worker makes of a server on the internet ends in time
//! (`src/deadline.rs`), with the runtime's timer.

use std::future::Future;
use std::time::Duration;

use worker::{AbortController, Delay, Fetch, Request, Result};

use crate::deadline::{ANSWER_WITHIN, within};

/// What `work` gives, or `None` once it has had [`ANSWER_WITHIN`] seconds.
pub async fn in_time<T>(work: impl Future<Output = T>) -> Option<T> {
    within(work, Delay::from(Duration::from_secs(ANSWER_WITHIN))).await
}

/// A server's whole answer.
pub struct Answer {
    pub status: u16,
    pub body: String,
}

/// Sends `req` and reads the answer to its end, or fails once the server
/// has had [`ANSWER_WITHIN`] seconds.
pub async fn ask(req: Request) -> Result<Answer> {
    let ctl = AbortController::default();
    let signal = ctl.signal();
    let answer = async {
        let mut res = Fetch::Request(req).send_with_signal(&signal).await?;
        Ok(Answer {
            status: res.status_code(),
            body: res.text().await?,
        })
    };
    if let Some(answer) = in_time(answer).await {
        return answer;
    }
    // Lets go of the connection too.
    ctl.abort();
    Err(worker::Error::RustError(format!(
        "no answer in {ANSWER_WITHIN} seconds"
    )))
}
