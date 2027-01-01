//! Cued's help desk: **Send feedback**, **Ask for help** and Jim's inbox,
//! from the shared `feedback` crates
//! (user guide: `feedback/docs/user/README.md`), on Cued's own origin.
//! `glue` hands each request to them; which path is whose is decided here.

use cued_wire::help::{PRODUCT, SUBJECTS, TOPICS};
use feedback_manage::wire;
use feedback_worker::support::{ASK_PATH, READ_PATH, REPLY_PATH};
use feedback_worker::{Config, SupportConfig};

/// Five sends a minute from one address, which is never stored
/// (`wrangler.toml`).
const LIMITER: &str = "FEEDBACK_LIMITER";

pub const FEEDBACK: Config = Config {
    product: PRODUCT,
    topics: &TOPICS,
    limiter: LIMITER,
};

pub const SUPPORT: SupportConfig = SupportConfig {
    product: PRODUCT,
    subjects: &SUBJECTS,
    limiter: LIMITER,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Desk {
    /// Anyone sends feedback, signed in or not.
    Feedback,
    /// Anyone asks for help, and reads the answer on their private link.
    Support,
    /// Only Cued's owner reads and answers.
    Inbox,
}

/// The part of the help desk at `path`, if any.
#[must_use]
pub fn desk(path: &str) -> Option<Desk> {
    match path {
        feedback_worker::PATH => Some(Desk::Feedback),
        ASK_PATH | READ_PATH | REPLY_PATH => Some(Desk::Support),
        wire::FEEDBACK_PATH | wire::SUPPORT_PATH => Some(Desk::Inbox),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_migration_is_the_shared_tables() -> Result<(), product_db::Error> {
        let made = [
            feedback_worker::migration()?,
            feedback_worker::support::migration()?,
            feedback_worker::seen::migration()?,
        ];
        assert_eq!(include_str!("../migrations/0002_help.sql"), made.concat());
        Ok(())
    }

    #[test]
    fn only_the_help_paths_are_the_desk_s() {
        assert_eq!(desk("/api/feedback"), Some(Desk::Feedback));
        assert_eq!(desk("/api/support/read"), Some(Desk::Support));
        assert_eq!(desk("/api/manage/support"), Some(Desk::Inbox));
        assert_eq!(desk("/api/manage/feedback"), Some(Desk::Inbox));
        assert_eq!(desk("/api/watchlist"), None);
        assert_eq!(desk("/api/manage"), None);
    }

    #[test]
    fn every_limit_the_worker_asks_for_is_set() {
        let config = include_str!("../wrangler.toml");
        for limiter in [LIMITER, "API_LIMITER", "SEARCH_LIMITER"] {
            let named = format!("name = \"{limiter}\"");
            assert!(config.contains(&named), "{limiter}");
        }
    }
}
