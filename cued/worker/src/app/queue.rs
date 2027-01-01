//! The queue for the title sources: every request to one takes a turn, so a
//! burst of searches waits its turn and never passes a source's limit
//! (CUED-T6), whichever copy of the Worker each search reached.

use auth_sdk_account::product::Store;
use cued_catalog::{Limit, NoAnswer, Request, Response, Source, Transport};
use product_db::{Error, Insert, Op, Order, Select};
use serde::Deserialize;

use super::column;
use crate::tables::TURNS;

/// The longest a person waits for a turn before they are told to try again.
const LONGEST_WAIT_MS: u64 = 10_000;

/// Kept between a source's limit and ours, since requests sent apart can
/// arrive closer together.
const MARGIN_MS: u64 = 500;

/// How often to try for a turn that others keep taking first.
const TRIES: usize = 20;

/// The title sources over the network, and the time.
#[allow(async_fn_in_trait)] // Workers run on one thread.
pub trait Sources {
    fn now_ms(&self) -> u64;

    async fn wait(&self, ms: u64);

    /// # Errors
    ///
    /// When the request can't be sent or no answer comes back.
    async fn send(&self, request: Request) -> Result<Response, NoAnswer>;
}

/// [`Sources`], one turn at a time. A turn is a row with the time it may be
/// used, and two requests can't take the same one: the table's key refuses
/// the second, which then takes the next.
pub(super) struct Queue<'a, S, T> {
    pub store: &'a S,
    pub sources: T,
}

#[derive(Deserialize)]
struct Turn {
    n: u64,
    at_ms: u64,
}

/// When the turn after `last` may be used. `last` has the latest first, and
/// at most as many as `limit` allows at once.
fn next(last: &[Turn], limit: Limit, now_ms: u64) -> u64 {
    // First come, first served.
    let behind = last.first().map_or(now_ms, |turn| turn.at_ms);
    let full = usize::try_from(limit.requests).is_ok_and(|most| last.len() >= most);
    let free = match last.last() {
        Some(oldest) if full => oldest.at_ms + limit.seconds * 1000 + MARGIN_MS,
        _ => now_ms,
    };
    now_ms.max(behind).max(free)
}

impl<S: Store, T: Sources> Transport for Queue<'_, S, T> {
    async fn turn(&self, source: Source, limit: Limit) -> Result<(), u64> {
        // A database that can't answer can't keep the title either.
        const NO_DATABASE: u64 = 60;
        for _ in 0..TRIES {
            let now_ms = self.sources.now_ms();
            let last = Select::all(&TURNS)
                .filter("source", Op::Eq, source.name())
                .order_by("n", Order::Desc)
                .limit(limit.requests);
            let last: Vec<Turn> = self.store.all(&last).await.map_err(|_| NO_DATABASE)?;
            let at_ms = next(&last, limit, now_ms);
            let wait_ms = at_ms - now_ms;
            if wait_ms > LONGEST_WAIT_MS {
                return Err(wait_ms.div_ceil(1000));
            }
            let turn = Insert::row(&TURNS)
                .value("source", source.name())
                .value("n", column(last.first().map_or(0, |turn| turn.n + 1)))
                .value("at_ms", column(at_ms));
            match self.store.write(&[turn.into()]).await {
                Ok(()) => {
                    if wait_ms > 0 {
                        self.sources.wait(wait_ms).await;
                    }
                    return Ok(());
                }
                // Somebody took it a moment ago.
                Err(Error::Database { .. }) => {}
                Err(_) => return Err(NO_DATABASE),
            }
        }
        Err(1)
    }

    async fn send(&self, request: Request) -> Result<Response, NoAnswer> {
        self.sources.send(request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMIT: Limit = Limit {
        requests: 3,
        seconds: 10,
    };

    #[test]
    fn a_turn_past_the_limit_waits_for_the_oldest_to_age_out() {
        let mut turns: Vec<Turn> = Vec::new();
        let mut take = |now_ms| {
            let at_ms = next(&turns[..turns.len().min(3)], LIMIT, now_ms);
            turns.insert(0, Turn { n: 0, at_ms });
            at_ms
        };
        assert_eq!([take(100), take(100), take(4_100)], [100, 100, 4_100]);
        // Full: these queue behind the first two, then behind the third.
        assert_eq!(take(5_000), 10_600);
        assert_eq!(take(5_000), 10_600);
        assert_eq!(take(5_000), 14_600);
        // Long after, there is no wait.
        assert_eq!(take(60_000), 60_000);
    }
}
