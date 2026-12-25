//! Blue Eel's help desk (user feedback phase 6): the feedback form,
//! Ask for help and the admin's inbox, from the shared `feedback` crates
//! ([user guide](../../../feedback/docs/user/README.md)), mounted on Blue
//! Eel's own origin. This Worker serves Blue Eel's pages too, so the form
//! posts to `/api/feedback` and `/api/support` on the page's own origin
//! and the page's `connect-src 'self'` holds (FDBK-004).
//!
//! What a route is and who may use it is decided here, natively, so
//! `cargo test` checks it; `lib.rs` only hands each request to
//! `feedback_worker` or `feedback_manage`.
//!
//! Nothing here carries a learner's name, progress or tracing (SPRK-011):
//! the form sends only the topic, rating and note the person picked and
//! typed, the page's path and the build, all checked by `feedback_model`.

use feedback_worker::{Config, SupportConfig};

/// The product's name in every body, checked against this one (FDBK-011).
pub const PRODUCT: &str = "blue-eel";

/// The rate-limit binding in `wrangler.toml` both routes share: five sends
/// a minute from one address, which is never stored.
pub const LIMITER: &str = "FEEDBACK_LIMITER";

/// The topics Send feedback offers, the same ids as the app's
/// (`../blue_eel/src/help_desk.rs`; a test below checks it).
pub const TOPICS: [&str; 5] = ["letters", "checking", "settings", "help", "other"];

/// What Ask for help offers under "What do you need help with?", the
/// same ids as the app's.
pub const SUBJECTS: [&str; 4] = ["using", "account", "privacy", "other"];

/// `/api/feedback`.
pub const FEEDBACK: Config = Config {
    product: PRODUCT,
    topics: &TOPICS,
    limiter: LIMITER,
};

/// `/api/support`, `/api/support/read` and `/api/support/reply`.
pub const SUPPORT: SupportConfig = SupportConfig {
    product: PRODUCT,
    subjects: &SUBJECTS,
    limiter: LIMITER,
};

/// The page a private link opens, `/support/<id>#<secret>`, is this
/// prerendered page for every id: `run_worker_first` sends `/support/*`
/// here, and the Worker answers it with this asset, so the link loads
/// with 200 (the secret, in the fragment, never reaches the Worker).
pub const SUPPORT_PAGE: &str = "/support";

/// The headers on a private link's page: the ones `_headers` gives every
/// Blue Eel page (`../blue_eel_cloudflare/_headers`, which a test below
/// checks this matches), set by the Worker because `_headers` doesn't
/// apply to what the Worker answers. Never cached, never indexed: each
/// address is someone's private link.
pub const PAGE_HEADERS: [(&str, &str); 9] = [
    (
        "Content-Security-Policy",
        "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self' https://api.blue-eel.jimhillr.com https://account.jimhillr.com; img-src 'self'; style-src 'self'; style-src-attr 'unsafe-inline'; font-src 'self'; manifest-src 'self'; worker-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
    ),
    ("Referrer-Policy", "no-referrer"),
    ("X-Content-Type-Options", "nosniff"),
    ("X-Frame-Options", "DENY"),
    (
        "Strict-Transport-Security",
        "max-age=31536000; includeSubDomains",
    ),
    (
        "Permissions-Policy",
        "camera=(), microphone=(), geolocation=(), payment=(), usb=()",
    ),
    ("Cross-Origin-Opener-Policy", "same-origin"),
    ("Cache-Control", "no-store"),
    ("X-Robots-Tag", "noindex, nofollow"),
];

/// Which of the help desk's routes a path is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Desk {
    /// Send feedback: `feedback_worker::handle_feedback`.
    Feedback,
    /// Ask for help and the private link: `feedback_worker::handle_support`.
    Support,
    /// The admin's Support and Feedback inbox:
    /// `feedback_manage::handle_staff`, after the token and the admin
    /// check.
    Staff,
    /// A private link's page, served from [`SUPPORT_PAGE`].
    SupportLink,
}

/// The help desk route `path` asks for, if any.
#[must_use]
pub fn desk(path: &str) -> Option<Desk> {
    use feedback_manage::wire::{FEEDBACK_PATH, SUPPORT_PATH};
    if path == feedback_worker::PATH {
        Some(Desk::Feedback)
    } else if path == feedback_worker::support::ASK_PATH
        || path == feedback_worker::support::READ_PATH
        || path == feedback_worker::support::REPLY_PATH
    {
        Some(Desk::Support)
    } else if path == FEEDBACK_PATH
        || path == SUPPORT_PATH
        || path
            .strip_prefix(SUPPORT_PATH)
            .is_some_and(|rest| rest.starts_with('/'))
    {
        Some(Desk::Staff)
    } else if path
        .strip_prefix("/support/")
        .is_some_and(|id| !id.is_empty() && !id.contains('/'))
    {
        Some(Desk::SupportLink)
    } else {
        None
    }
}

/// Whether the inbox may be shown to someone with these permissions:
/// Blue Eel's admin only. Appointed experts review letters; they don't
/// read what families ask.
#[must_use]
pub fn is_staff(permissions: crate::access::Permissions) -> bool {
    permissions.appoint
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::access::Permissions;

    #[test]
    fn each_path_goes_to_its_desk() {
        assert_eq!(desk("/api/feedback"), Some(Desk::Feedback));
        assert_eq!(desk("/api/support"), Some(Desk::Support));
        assert_eq!(desk("/api/support/read"), Some(Desk::Support));
        assert_eq!(desk("/api/support/reply"), Some(Desk::Support));
        assert_eq!(desk("/api/manage/feedback"), Some(Desk::Staff));
        assert_eq!(desk("/api/manage/support"), Some(Desk::Staff));
        assert_eq!(desk("/api/manage/support/abc"), Some(Desk::Staff));
        assert_eq!(desk("/support/0123abcd"), Some(Desk::SupportLink));
        for other in [
            "/api/notes",
            "/api/manage",
            "/api/manage/supportx",
            "/support",
            "/support/",
            "/support/a/b",
            "/api/feedbacks",
            "/help",
        ] {
            assert_eq!(desk(other), None, "{other}");
        }
    }

    #[test]
    fn the_experts_notes_moved_off_the_feedback_path() {
        assert_ne!(crate::feedback::wire::PATH, feedback_worker::PATH);
        assert_eq!(
            crate::api::route("GET", feedback_worker::PATH),
            crate::api::Route::NotFound
        );
    }

    #[test]
    fn only_the_admin_reads_the_inbox() {
        let expert = Permissions {
            tune: true,
            appoint: false,
        };
        let admin = Permissions {
            tune: true,
            appoint: true,
        };
        assert!(!is_staff(Permissions::default()));
        assert!(!is_staff(expert));
        assert!(is_staff(admin));
    }

    #[test]
    fn the_app_offers_the_same_topics_and_subjects() {
        let app = include_str!("../../blue_eel/src/help_desk.rs");
        for id in TOPICS.iter().chain(SUBJECTS.iter()) {
            assert!(app.contains(&format!("\"{id}\"")), "the app has no {id}");
        }
        assert!(app.contains(&format!("\"{PRODUCT}\"")));
    }

    /// The privacy page and the guide promise what the daily sweep keeps.
    #[test]
    fn the_privacy_promise_is_what_the_sweep_does() {
        let kept = format!(
            "about {} years",
            feedback_worker::retention::KEEP_DAYS / 365
        );
        for text in [
            include_str!("../../blue_eel/src/pages/privacy.rs"),
            include_str!("../../docs/user/blue-eel.md"),
        ] {
            assert!(text.contains(&kept), "no {kept}");
        }
    }

    #[test]
    fn the_migration_is_exactly_the_feedback_crates_tables() {
        let file = include_str!("../migrations/0025_blue_eel_help_desk.sql");
        let feedback = feedback_worker::migration().expect("feedback tables");
        let support = feedback_worker::support::migration().expect("support tables");
        let after_header: String = file
            .lines()
            .skip_while(|line| {
                line.starts_with("-- Blue Eel")
                    || line.starts_with("-- tables")
                    || line.starts_with("-- feedback_worker")
                    || line.starts_with("-- checks")
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(
            after_header.trim(),
            format!("{}\n{}", feedback.trim(), support.trim())
        );
    }

    #[test]
    fn the_link_page_has_every_page_header_blue_eel_sets() {
        let headers = include_str!("../../blue_eel_cloudflare/_headers");
        let every_page = headers
            .split("\n/*\n")
            .nth(1)
            .and_then(|rest| rest.split("\n\n").next())
            .expect("_headers has a /* rule");
        let mut set = 0;
        for line in every_page.lines() {
            let (name, value) = line.trim().split_once(": ").expect("a header line");
            assert!(
                PAGE_HEADERS.contains(&(name, value)),
                "{name}: {value} is missing"
            );
            set += 1;
        }
        assert_eq!(set, 7);
    }

    #[test]
    fn wrangler_binds_the_limiter_and_serves_the_link_page() {
        let wrangler = include_str!("../wrangler.toml");
        assert!(wrangler.contains(&format!("name = \"{LIMITER}\"")));
        assert!(wrangler.contains("\"/support/*\""));
        assert!(wrangler.contains("directory = \"../blue_eel/dist/public\""));
    }
}
