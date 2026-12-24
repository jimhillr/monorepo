//! How long the Worker waits for another server (PERF-401). A server that
//! takes a request and never answers must not hold up the next poll, or
//! every fan loses the scores. Plain Rust, so the rule is tested;
//! `glue/ask.rs` gives it the runtime's timer.

use std::future::{Future, poll_fn};
use std::pin::pin;
use std::task::Poll;

/// Seconds a server has to answer in full, headers and body. Less than the
/// shortest wait between polls, so a silent server costs about one poll.
pub const ANSWER_WITHIN: u64 = 8;

/// What `work` gives, or `None` when `timer` ends first. `work` is dropped
/// then, so nothing waits for it any longer.
pub async fn within<T>(
    work: impl Future<Output = T>,
    timer: impl Future<Output = ()>,
) -> Option<T> {
    let mut work = pin!(work);
    let mut timer = pin!(timer);
    poll_fn(|cx| {
        if let Poll::Ready(done) = work.as_mut().poll(cx) {
            return Poll::Ready(Some(done));
        }
        timer.as_mut().poll(cx).map(|()| None)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board;
    use crate::format::{FeedState, Game};
    use crate::schedule::{self, POLL_SECONDS};
    use crate::source::{Fixture, Source, SourceError};
    use crate::time;
    use std::future::{pending, ready};
    use std::task::{Context, Waker};

    /// The answer of a future that has one at its first poll.
    fn now_or_never<T>(work: impl Future<Output = T>) -> Option<T> {
        match pin!(work).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(done) => Some(done),
            Poll::Pending => None,
        }
    }

    #[test]
    fn an_answer_in_time_is_kept() {
        assert_eq!(now_or_never(within(ready(7), pending())), Some(Some(7)));
        // Both at once: the answer is here, so it counts.
        assert_eq!(now_or_never(within(ready(7), ready(()))), Some(Some(7)));
    }

    #[test]
    fn a_server_that_never_answers_ends_with_the_timer() {
        assert_eq!(now_or_never(within(pending::<u8>(), ready(()))), Some(None));
        // And not before it.
        assert_eq!(now_or_never(within(pending::<u8>(), pending())), None);
    }

    #[test]
    fn a_body_that_never_ends_is_no_answer_either() {
        let headers_only = async {
            let status = ready(200).await;
            pending::<()>().await;
            status
        };
        assert_eq!(now_or_never(within(headers_only, ready(()))), Some(None));
    }

    #[test]
    fn the_next_ask_comes_on_time_after_a_silent_one() {
        let during = time::parse("2026-12-13T19:42:10Z").unwrap_or_default();
        let games = Fixture.parse(Fixture.built_in());
        let good = board::refresh(None, "fixture", games, during);

        // The poll 10 seconds later gets no answer, as in the alarm.
        let asked = during + POLL_SECONDS;
        let reply = now_or_never(within(pending::<Vec<Game>>(), ready(())))
            .unwrap_or_else(|| panic!("the poll is still waiting"))
            .ok_or_else(|| SourceError("no answer".into()));
        let file = board::refresh(Some(&good), "fixture", reply, asked);
        assert_eq!(file.state, FeedState::Stale);
        assert_eq!(file.games, good.games);

        let wait = schedule::next_alarm(&file.games, asked, POLL_SECONDS);
        assert_eq!(wait, POLL_SECONDS);
        // Two silent polls in a row still leave time for a third before the
        // page takes the scores down.
        let third = 3 * wait + 2 * ANSWER_WITHIN;
        assert!(third < board::STALE_AFTER);
    }

    #[test]
    fn a_silent_server_is_given_up_before_the_next_poll_is_due() {
        const { assert!(ANSWER_WITHIN < POLL_SECONDS) };
    }
}
