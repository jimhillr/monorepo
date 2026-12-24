//! `design_system_health`: the runway bar's levels and the graceful
//! degradation modes from `design_system` decision 0004.
//!
//! It holds the four levels (`good`, `watch`, `critical`, `unknown`), the
//! money and capacity thresholds that make them, the three modes (normal,
//! conserve, shed) and the feature classes (`essential`, `standard`,
//! `optional`), what `GET /v1/health` answers and its reader, the
//! `x-jimhillr-health` header, the shared 503 and 429 answers, and the
//! runway bar's words and no-JavaScript HTML.
//!
//! The crate has no dependencies, so Workers and every pinned Dioxus
//! version can use it, and it builds for `wasm32-unknown-unknown`. Nothing
//! in it is about a person: the same file and the same answers go to
//! everyone (DEG-101, DEG-106).

mod answer;
mod bar;
mod html;
mod json;
mod level;
mod report;
mod switch;
mod thresholds;
mod time;

pub use answer::{Answer, ErrorKind, Links, Reason};
pub use bar::{BAR_CLASS, Live, MONEY_LABEL, SPONSOR_LABEL, Showing};
pub use html::{BarLinks, bar_html};
pub use level::{Class, Level, Mode, Treatment};
pub use report::{Cause, HealthReport, Meter, MoneySignal};
pub use switch::{BAR_ON, bar_shows};
pub use thresholds::{
    CRITICAL_MONTHS, CRITICAL_PCT, DEFAULT_LOW_MONTHS, MoneyStatus, WATCH_PCT, capacity_level,
    money_level,
};

/// The response header every API answer carries with the product's level
/// (decision 0004 point 6). The runway bar reads it.
pub const HEALTH_HEADER: &str = "x-jimhillr-health";

/// Where a product's own API answers its health (DEG-106), to the
/// product's own site only: [`HealthReport::api_body`].
pub const HEALTH_PATH: &str = "/v1/health";

/// A health report older than this is answered as `unknown` (3 days).
pub const STALE_AFTER_SECS: i64 = 3 * 24 * 60 * 60;

/// The largest health report the reader accepts. A real one is well
/// under 4 KiB; anything bigger reads as `unknown` (P10-3).
pub const MAX_HEALTH_BYTES: usize = 64 * 1024;
