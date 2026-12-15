//! The shared answers for a slowed or refused request (decision 0004
//! point 6, DEG-104 and DEG-105).
//!
//! The body's field names are the ones the 402 body uses (`error`,
//! `reason`, `human`, `docs`, cost 0001), plus the optional `level`,
//! `message`, `retry_after_s` and `money`. Its type is to live in
//! `pay402`; until that crate exists the shape is mirrored here, and this
//! module moves onto `pay402`'s type once it lands.

use crate::json::write_string;
use crate::{HEALTH_HEADER, Level};

/// What went wrong, as the body's `error`, and the status it answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrorKind {
    /// Shed: the feature is off for now. `503` with `Retry-After`.
    Busy,
    /// Over a per-route, per-account or per-pass limit. `429` with
    /// `Retry-After`.
    RateLimited,
    /// A request without a site pass (the product API design). `403`.
    SiteOnly,
}

impl ErrorKind {
    /// The body's `error` value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Busy => "busy",
            Self::RateLimited => "rate_limited",
            Self::SiteOnly => "site_only",
        }
    }

    /// The HTTP status.
    #[must_use]
    pub const fn status(self) -> u16 {
        match self {
            Self::Busy => 503,
            Self::RateLimited => 429,
            Self::SiteOnly => 403,
        }
    }
}

/// Why, as the body's `reason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reason {
    /// The product's free limits or budgets.
    Capacity,
    /// The suite's money, only when Jim turned a mode on by hand.
    Runway,
    /// A request without a site pass.
    SiteOnly,
}

impl Reason {
    /// The body's `reason` value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Capacity => "capacity",
            Self::Runway => "runway",
            Self::SiteOnly => "site_only",
        }
    }
}

/// Where the answer sends people, all on our own origins (DEG-110: never
/// GitHub, never internal docs).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Links {
    /// The sponsor portal for a person, such as
    /// `https://sponsor.jimhillr.com/bear-down?from=busy`.
    pub human: String,
    /// The API's docs page, such as `https://bear-down.jimhillr.com/api`.
    pub docs: String,
    /// The app's own money page, such as `https://bear-down.jimhillr.com/money`.
    pub money: Option<String>,
}

/// A complete answer: status, headers and JSON body. The same for every
/// caller in the same situation (DEG-101).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub headers: Vec<(&'static str, String)>,
    pub body: String,
}

impl Answer {
    /// `503`: shed mode turned this feature off for now.
    #[must_use]
    pub fn busy(
        reason: Reason,
        retry_after_s: u32,
        level: Level,
        message: &str,
        links: &Links,
    ) -> Self {
        Notice {
            kind: ErrorKind::Busy,
            reason,
            retry_after_s: Some(retry_after_s),
            level,
            message,
            links,
        }
        .answer()
    }

    /// `429`: over this route's, account's or site pass's limit.
    #[must_use]
    pub fn rate_limited(
        reason: Reason,
        retry_after_s: u32,
        level: Level,
        message: &str,
        links: &Links,
    ) -> Self {
        let kind = ErrorKind::RateLimited;
        Notice {
            kind,
            reason,
            retry_after_s: Some(retry_after_s),
            level,
            message,
            links,
        }
        .answer()
    }

    /// `403`: the API answers the product's own site only.
    #[must_use]
    pub fn site_only(level: Level, message: &str, links: &Links) -> Self {
        let (kind, reason) = (ErrorKind::SiteOnly, Reason::SiteOnly);
        Notice {
            kind,
            reason,
            retry_after_s: None,
            level,
            message,
            links,
        }
        .answer()
    }

    /// The value of a header, if the answer has it.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// Everything one answer says, before it is written out.
struct Notice<'a> {
    kind: ErrorKind,
    reason: Reason,
    retry_after_s: Option<u32>,
    level: Level,
    message: &'a str,
    links: &'a Links,
}

impl Notice<'_> {
    fn answer(&self) -> Answer {
        let mut headers = vec![
            ("content-type", "application/json".to_string()),
            ("cache-control", "no-store".to_string()),
            (HEALTH_HEADER, self.level.as_str().to_string()),
        ];
        if let Some(secs) = self.retry_after_s {
            headers.push(("retry-after", secs.to_string()));
        }
        Answer {
            status: self.kind.status(),
            headers,
            body: self.body(),
        }
    }

    fn body(&self) -> String {
        let mut out = String::from("{");
        let mut field = |name: &str, value: &str| {
            if out.len() > 1 {
                out.push(',');
            }
            write_string(&mut out, name);
            out.push(':');
            write_string(&mut out, value);
        };
        field("error", self.kind.as_str());
        field("reason", self.reason.as_str());
        field("human", &self.links.human);
        field("docs", &self.links.docs);
        field("level", self.level.as_str());
        field("message", self.message);
        if let Some(money) = &self.links.money {
            field("money", money);
        }
        if let Some(secs) = self.retry_after_s {
            out.push_str(",\"retry_after_s\":");
            out.push_str(&secs.to_string());
        }
        out.push('}');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{Answer, ErrorKind, Links, Reason};
    use crate::json::{Value, parse};
    use crate::{HEALTH_HEADER, Level};

    fn links() -> Links {
        Links {
            human: "https://sponsor.jimhillr.com/bear-down?from=busy".to_string(),
            docs: "https://bear-down.jimhillr.com/api".to_string(),
            money: Some("https://bear-down.jimhillr.com/money".to_string()),
        }
    }

    fn text<'a>(body: &'a Value, key: &str) -> Option<&'a str> {
        body.get(key).and_then(Value::as_str)
    }

    #[test]
    fn busy_matches_the_documented_body() {
        let message = "Bear Down is busy and saving its free hosting. Try again in about a minute.";
        let a = Answer::busy(Reason::Capacity, 60, Level::Critical, message, &links());
        assert_eq!(a.status, 503);
        assert_eq!(a.header("Retry-After"), Some("60"));
        assert_eq!(a.header(HEALTH_HEADER), Some("critical"));
        assert_eq!(a.header("content-type"), Some("application/json"));
        let body = parse(&a.body).unwrap_or(Value::Null);
        assert_eq!(text(&body, "error"), Some("busy"));
        assert_eq!(text(&body, "reason"), Some("capacity"));
        assert_eq!(
            text(&body, "human"),
            Some("https://sponsor.jimhillr.com/bear-down?from=busy")
        );
        assert_eq!(
            text(&body, "docs"),
            Some("https://bear-down.jimhillr.com/api")
        );
        assert_eq!(text(&body, "level"), Some("critical"));
        assert_eq!(text(&body, "message"), Some(message));
        assert_eq!(
            text(&body, "money"),
            Some("https://bear-down.jimhillr.com/money")
        );
        assert_eq!(
            body.get("retry_after_s").and_then(Value::as_f64),
            Some(60.0)
        );
    }

    #[test]
    fn rate_limited_is_429_with_retry_after() {
        let a = Answer::rate_limited(Reason::Runway, 120, Level::Watch, "Slow down", &links());
        assert_eq!((a.status, a.header("retry-after")), (429, Some("120")));
        let body = parse(&a.body).unwrap_or(Value::Null);
        assert_eq!(text(&body, "error"), Some("rate_limited"));
        assert_eq!(text(&body, "reason"), Some("runway"));
    }

    #[test]
    fn site_only_is_403_without_retry_after() {
        let no_money = Links {
            money: None,
            ..links()
        };
        let a = Answer::site_only(Level::Good, "Use the site", &no_money);
        assert_eq!((a.status, a.header("retry-after")), (403, None));
        let body = parse(&a.body).unwrap_or(Value::Null);
        assert_eq!(text(&body, "error"), Some("site_only"));
        assert_eq!(text(&body, "reason"), Some("site_only"));
        assert_eq!(body.get("money"), None);
        assert_eq!(body.get("retry_after_s"), None);
    }

    #[test]
    fn statuses_follow_deg_105() {
        assert_eq!(ErrorKind::Busy.status(), 503);
        assert_eq!(ErrorKind::RateLimited.status(), 429);
        assert_eq!(ErrorKind::SiteOnly.status(), 403);
    }

    #[test]
    fn messages_are_escaped() {
        let a = Answer::busy(Reason::Capacity, 1, Level::Critical, "a \"b\"\n", &links());
        let body = parse(&a.body).unwrap_or(Value::Null);
        assert_eq!(text(&body, "message"), Some("a \"b\"\n"));
    }
}
