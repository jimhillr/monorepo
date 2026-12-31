//! What a product's `attention()` answers: numbers and one date, never
//! what the requests say or who sent them.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::Inbox;

/// What waits for a product's admin. An inbox the product doesn't have, or
/// doesn't count yet, is left out. Any other field is refused, so nothing
/// can be added on one side and shown on the other by mistake.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Attention {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub privacy: Option<Privacy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub support: Option<Open>,
    /// Experts' answers nobody has replied to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answers: Option<Open>,
    /// Experts' notes nobody has replied to or taken up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<Open>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feedback: Option<Fresh>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access: Option<Open>,
}

/// Privacy requests, the only ones with a date to answer by.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Privacy {
    pub open: u32,
    /// When the oldest open one is due.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oldest_due: Option<Day>,
}

/// Requests waiting for an answer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Open {
    pub open: u32,
}

/// Feedback nobody has read yet.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fresh {
    pub new: u32,
}

/// A UTC day, `YYYY-MM-DD`. It reads nothing else, so a date can't carry
/// text. Days compare in calendar order.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Day(String);

impl Day {
    /// `text` as a day, or `None` unless it is `YYYY-MM-DD`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let digits = |part: &str, len: usize| {
            (part.len() == len && part.bytes().all(|b| b.is_ascii_digit()))
                .then(|| part.parse::<u32>().ok())
                .flatten()
        };
        let mut parts = text.split('-');
        let (year, month, day) = (parts.next()?, parts.next()?, parts.next()?);
        let valid = parts.next().is_none()
            && digits(year, 4).is_some()
            && digits(month, 2).is_some_and(|m| (1..=12).contains(&m))
            && digits(day, 2).is_some_and(|d| (1..=31).contains(&d));
        valid.then(|| Self(text.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for Day {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::parse(&text).ok_or("a day is YYYY-MM-DD")
    }
}

impl From<Day> for String {
    fn from(day: Day) -> Self {
        day.0
    }
}

impl Attention {
    /// How many wait in `inbox`; `None` when the product doesn't count it.
    #[must_use]
    pub fn count(&self, inbox: Inbox) -> Option<u32> {
        match inbox {
            Inbox::Privacy => self.privacy.as_ref().map(|p| p.open),
            Inbox::Support => self.support.map(|s| s.open),
            Inbox::Answers => self.answers.map(|a| a.open),
            Inbox::Notes => self.notes.map(|n| n.open),
            Inbox::Feedback => self.feedback.map(|f| f.new),
            Inbox::Access => self.access.map(|a| a.open),
        }
    }

    /// Each inbox with something in it, in words: `2 privacy requests`.
    /// Empty when nothing needs the admin.
    #[must_use]
    pub fn needs(&self) -> Vec<String> {
        Inbox::ALL
            .into_iter()
            .filter_map(|inbox| inbox.waiting(self.count(inbox)?))
            .collect()
    }

    /// When the oldest open privacy request is due.
    #[must_use]
    pub fn oldest_due(&self) -> Option<&Day> {
        self.privacy
            .as_ref()
            .filter(|p| p.open > 0)?
            .oldest_due
            .as_ref()
    }

    /// Whether something was due before `today`.
    #[must_use]
    pub fn late(&self, today: &Day) -> bool {
        self.oldest_due().is_some_and(|due| due < today)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    fn full() -> Attention {
        Attention {
            privacy: Some(Privacy {
                open: 2,
                oldest_due: Day::parse("2027-01-05"),
            }),
            support: Some(Open { open: 1 }),
            answers: Some(Open { open: 4 }),
            notes: Some(Open { open: 5 }),
            feedback: Some(Fresh { new: 3 }),
            access: Some(Open { open: 0 }),
        }
    }

    #[test]
    fn it_is_the_json_the_decision_shows() {
        let json = r#"{"privacy":{"open":2,"oldest_due":"2027-01-05"},"support":{"open":1},"answers":{"open":4},"notes":{"open":5},"feedback":{"new":3},"access":{"open":0}}"#;
        assert_eq!(serde_json::to_string(&full()).unwrap(), json);
        assert_eq!(serde_json::from_str::<Attention>(json).unwrap(), full());
        assert_eq!(
            serde_json::from_str::<Attention>("{}").unwrap(),
            Attention::default()
        );
    }

    /// Everything in the fullest answer is a count or a day.
    #[test]
    fn accs_001_only_counts_and_dates_are_written() {
        let json = serde_json::to_value(full()).unwrap();
        for (inbox, fields) in json.as_object().unwrap() {
            for (field, value) in fields.as_object().unwrap() {
                let plain = match value {
                    Value::Number(n) => n.is_u64(),
                    Value::String(s) => Day::parse(s).is_some(),
                    _ => false,
                };
                assert!(plain, "{inbox}.{field} is {value}");
            }
        }
    }

    #[test]
    fn accs_001_any_other_field_or_text_is_refused() {
        for bad in [
            r#"{"email":"ana@example.com"}"#,
            r#"{"access":{"open":1,"from":"ana@example.com"}}"#,
            r#"{"support":{"open":1,"question":"How do I start?"}}"#,
            r#"{"feedback":{"new":1,"note":"Great"}}"#,
            r#"{"privacy":{"open":1,"subject":"Delete me"}}"#,
            r#"{"privacy":{"open":1,"oldest_due":"Ana, 2027-01-05"}}"#,
            r#"{"access":{"open":"one"}}"#,
            r#"{"access":{"open":-1}}"#,
        ] {
            assert!(serde_json::from_str::<Attention>(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_day_is_only_a_day() {
        for bad in [
            "",
            "2027-1-5",
            "2027-13-01",
            "2027-01-32",
            "2027-01-00",
            "2027-01-05T00:00",
            "2027-01-05-",
            "+027-01-05",
        ] {
            assert_eq!(Day::parse(bad), None, "{bad}");
        }
        assert_eq!(Day::parse("2027-01-05").unwrap().to_string(), "2027-01-05");
    }

    #[test]
    fn only_what_waits_is_said() {
        assert_eq!(
            full().needs(),
            [
                "2 privacy requests",
                "1 support request",
                "4 experts' answers",
                "5 experts' notes",
                "3 new pieces of feedback"
            ]
        );
        assert_eq!(Attention::default().needs(), Vec::<String>::new());
    }

    #[test]
    fn it_is_late_the_day_after_it_was_due() {
        let day = |d| Day::parse(d).unwrap();
        assert!(!full().late(&day("2027-01-05")));
        assert!(full().late(&day("2027-01-06")));
        assert!(!Attention::default().late(&day("2027-01-06")));
        // A leftover date with nothing open is not late.
        let done = Attention {
            privacy: Some(Privacy {
                open: 0,
                oldest_due: Day::parse("2027-01-05"),
            }),
            ..Attention::default()
        };
        assert!(!done.late(&day("2027-01-06")));
    }
}
