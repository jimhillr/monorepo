//! `RetiredOddsmaker`: the first `Oddsmaker`'s Durable Object namespace,
//! renamed out of the way (migration `v4` in `wrangler.toml`) when the odds
//! Container moved to Durable Object scheduling. Cloudflare can't move a
//! Container application to that policy, and the replacement application
//! needs a Durable Object namespace of its own, so the new `Oddsmaker` is a
//! new class and the old application (`[[retired]]` in
//! `standards/resources.toml`) stays bound to this one until it is deleted.
//!
//! It starts nothing: no Container, no D1 write, no network. An alarm left
//! from before the move, or any request, clears the old storage. A later
//! migration deletes the class once the old application is gone
//! (`bear_down/issues/odds-retired-oddsmaker-class.md`).

use worker::{DurableObject, Env, Request, Response, Result, State, durable_object};

#[durable_object(alarm)]
pub struct RetiredOddsmaker {
    state: State,
}

impl DurableObject for RetiredOddsmaker {
    fn new(state: State, _env: Env) -> Self {
        Self { state }
    }

    /// Nothing should reach it (no binding names this class); a request
    /// that does clears the old storage too.
    async fn fetch(&self, _req: Request) -> Result<Response> {
        self.state.storage().delete_all().await?;
        Ok(Response::ok("retired")?.with_status(410))
    }

    async fn alarm(&self) -> Result<Response> {
        self.state.storage().delete_all().await?;
        Response::ok("retired")
    }
}
