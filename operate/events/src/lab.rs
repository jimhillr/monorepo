//! `POST /lab/publish`, for the load eval: publishes one made-up check
//! result, since a load generator can't call Workers RPC. It is there only
//! while `JIMHILLR_PERF` is set, which only `mise run perf` does, on the
//! machine it runs on (PERF-102).

use events_envelope::event::{Checks, ChecksState};
use events_envelope::{Branch, CommitId, Data, Event, EventId, Link, Source, Time};
use worker::{Date, Env, Response, Result};

use crate::glue::{Ask, ask};

pub const PATH: &str = "/lab/publish";

pub fn on(env: &Env) -> bool {
    env.var("JIMHILLR_PERF").is_ok()
}

fn event() -> std::result::Result<Event, String> {
    let ms = Date::now().as_millis();
    Event::new(
        EventId::parse(&format!("lab:{ms}:{}", js_sys::Math::random().to_bits()))?,
        Source::GitHub,
        Time::from_unix(ms / 1000),
        Branch::parse("claude/lab")?,
        Data::ChecksFinished(Checks {
            number: 1,
            head: CommitId::parse(&"0".repeat(40))?,
            state: ChecksState::Passed,
            link: Link::parse("https://github.com/jimhillr/monorepo/pull/1")?,
        }),
    )
}

pub async fn publish(env: &Env) -> Result<Response> {
    Response::ok(ask(env, &Ask::Publish(event()?)).await?)
}
