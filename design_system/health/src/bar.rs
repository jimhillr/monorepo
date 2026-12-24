//! What the runway bar shows and says (decision 0004 points 2, 3 and 6;
//! DEG-104 and DEG-110). Every app's bar takes its words from here, the
//! Dioxus component and the no-JavaScript HTML alike.

use crate::{Cause, HealthReport, Level, MAX_HEALTH_BYTES};

/// The class on the bar's wrapper; `css/health.css` styles it by its
/// `data-level`.
pub const BAR_CLASS: &str = "ds-runway";

/// What the app's API or host last said about its health, straight from an
/// answer the app got. It lives in the page's memory only (DEG-106).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Live {
    /// The level in the `x-jimhillr-health` header.
    Level(Level),
    /// The host refused our code because a daily limit is used up.
    CapHit,
}

impl Live {
    /// Reads an answer. `health` is its `x-jimhillr-health` header, if it
    /// has one, and `body` its text when the status is an error (empty
    /// otherwise). `None` means the answer says nothing about health.
    ///
    /// Only an error without our header can be the host's: Cloudflare
    /// answers a Worker over its daily requests with a page or a line that
    /// says "error code: 1027" or "Error 1027".
    #[must_use]
    pub fn from_answer(status: u16, health: Option<&str>, body: &str) -> Option<Self> {
        if let Some(level) = health.map(Level::parse) {
            return (level != Level::Unknown).then_some(Self::Level(level));
        }
        let host_error = status >= 400 && body.len() <= MAX_HEALTH_BYTES;
        if !host_error {
            return None;
        }
        let body = body.to_ascii_lowercase();
        let cap = body.contains("error code: 1027") || body.contains("error 1027");
        cap.then_some(Self::CapHit)
    }
}

/// One state of the bar: its colour, its label and the explainer's words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Showing {
    /// No data, or data older than 3 days.
    #[default]
    Unknown,
    /// Green. `sponsored` when the money half is known to be green too.
    Good { sponsored: bool },
    /// Yellow, and which half made it so, when known.
    Watch(Option<Cause>),
    /// Red, and which half made it so, when known.
    Critical(Option<Cause>),
    /// Red: the host's daily limit is used up until 00:00 UTC.
    Paused,
}

impl Showing {
    /// Every state, for the preview sheet and tests, in order of worry.
    pub const ALL: [Self; 9] = [
        Self::Unknown,
        Self::Good { sponsored: true },
        Self::Good { sponsored: false },
        Self::Watch(Some(Cause::Capacity)),
        Self::Watch(Some(Cause::Money)),
        Self::Watch(None),
        Self::Critical(Some(Cause::Money)),
        Self::Critical(Some(Cause::Capacity)),
        Self::Paused,
    ];

    /// The state for the app's health report and what its API last said.
    ///
    /// The bar shows the worse of the two. The header carries capacity, so
    /// a `critical` one means "may stop soon" even while the file is red
    /// for money.
    #[must_use]
    pub fn new(report: &HealthReport, live: Option<Live>) -> Self {
        match live {
            Some(Live::CapHit) => return Self::Paused,
            Some(Live::Level(Level::Critical)) => return Self::Critical(Some(Cause::Capacity)),
            Some(Live::Level(level)) if report.level.worse(level) != report.level => {
                let cause = (level == Level::Watch).then_some(Cause::Capacity);
                return Self::at(level, cause, false);
            }
            Some(Live::Level(_)) | None => {}
        }
        let sponsored = report
            .money
            .as_ref()
            .is_some_and(|m| m.level == Level::Good);
        Self::at(report.level, report.cause(), sponsored)
    }

    const fn at(level: Level, cause: Option<Cause>, sponsored: bool) -> Self {
        match level {
            Level::Unknown => Self::Unknown,
            Level::Good => Self::Good { sponsored },
            Level::Watch => Self::Watch(cause),
            Level::Critical => Self::Critical(cause),
        }
    }

    /// The level whose colour the strip has.
    #[must_use]
    pub const fn level(self) -> Level {
        match self {
            Self::Unknown => Level::Unknown,
            Self::Good { .. } => Level::Good,
            Self::Watch(_) => Level::Watch,
            Self::Critical(_) | Self::Paused => Level::Critical,
        }
    }

    /// The state in a few words: the text beside the strip in accessible
    /// mode, and the end of the button's accessible name. Red for money
    /// alone never says the app may stop, because it won't (point 5).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Unknown => "Health not known",
            Self::Good { .. } => "Running well",
            Self::Watch(_) => "Running low",
            Self::Critical(Some(Cause::Money)) => "Paid for by its maker",
            Self::Critical(_) => "May stop soon",
            Self::Paused => "Paused until 00:00 UTC",
        }
    }

    /// The button's accessible name.
    #[must_use]
    pub fn name(self, app: &str) -> String {
        format!("{app} health: {}. What this means", self.label())
    }

    /// The explainer's first sentences: what the colour means today.
    #[must_use]
    pub fn lead(self, app: &str) -> String {
        match self {
            Self::Unknown => format!("{app} is free and stays free."),
            Self::Good { sponsored: true } => {
                format!("{app} is running well and sponsors cover its costs.")
            }
            Self::Good { sponsored: false } => format!("{app} is running well."),
            Self::Watch(Some(Cause::Money)) => {
                format!("The money that keeps {app} running is low. That slows nothing down.")
            }
            Self::Watch(Some(Cause::Capacity)) => {
                format!("{app} is running low on its free hosting, so a few extras run less often.")
            }
            Self::Watch(None) => {
                format!("{app} is holding back a little, so a few extras run less often.")
            }
            Self::Critical(Some(Cause::Money)) => format!(
                "{app} costs more to run than sponsors give, and its maker pays the difference for now."
            ),
            Self::Critical(_) => format!(
                "{app} may stop for a while soon. It keeps your account and your data safe either way."
            ),
            Self::Paused => format!(
                "{app} reached today's free hosting limit, so some parts may not load. Nothing you did caused it. It's back at 00:00 UTC."
            ),
        }
    }

    /// The explainer's second paragraph: free, and what sponsorships do.
    /// `None` for [`Showing::Unknown`], which says only that the app is
    /// free and where the money page is (degradation.md).
    #[must_use]
    pub const fn promise(self, takes_money: bool) -> Option<&'static str> {
        match (self, takes_money) {
            (Self::Unknown, _) => None,
            (_, true) => {
                Some("It's free and stays free. Sponsorships support every jimhillr app together.")
            }
            (_, false) => Some(
                "It's free and stays free. We don't take money yet. When we do, sponsorships will support every jimhillr app together.",
            ),
        }
    }
}

/// The words on the link to the app's own money page.
pub const MONEY_LABEL: &str = "Where the money goes";

/// The words on the link to the sponsor portal.
pub const SPONSOR_LABEL: &str = "Sponsor";

#[cfg(test)]
mod tests {
    use super::{Live, Showing};
    use crate::{Cause, HealthReport, Level, MAX_HEALTH_BYTES, Meter, MoneySignal};

    fn report(level: Level, money: Level, capacity: Level) -> HealthReport {
        HealthReport {
            level,
            money: Some(MoneySignal {
                level: money,
                ..MoneySignal::default()
            }),
            capacity: vec![Meter {
                level: capacity,
                ..Meter::default()
            }],
            ..HealthReport::default()
        }
    }

    #[test]
    fn the_header_says_the_level() {
        let read = |h| Live::from_answer(200, Some(h), "");
        assert_eq!(read("critical"), Some(Live::Level(Level::Critical)));
        assert_eq!(read("good"), Some(Live::Level(Level::Good)));
        assert_eq!(read("purple"), None);
        assert_eq!(Live::from_answer(200, None, ""), None);
    }

    #[test]
    fn only_the_hosts_own_error_is_a_cap() {
        for body in ["error code: 1027", "<title>Error 1027</title>"] {
            assert_eq!(Live::from_answer(429, None, body), Some(Live::CapHit));
            assert_eq!(Live::from_answer(200, None, body), None, "a page about it");
            assert_eq!(
                Live::from_answer(503, Some("watch"), body),
                Some(Live::Level(Level::Watch)),
                "our own answer wins"
            );
        }
        assert_eq!(Live::from_answer(429, None, "error code: 1015"), None);
        assert_eq!(Live::from_answer(500, None, "oops"), None);
        let big = format!("error code: 1027{}", " ".repeat(MAX_HEALTH_BYTES));
        assert_eq!(Live::from_answer(429, None, &big), None);
    }

    #[test]
    fn the_file_alone_sets_the_state() {
        use Level::{Critical, Good, Unknown, Watch};
        let show = |l, m, c| Showing::new(&report(l, m, c), None);
        assert_eq!(show(Unknown, Unknown, Unknown), Showing::Unknown);
        assert_eq!(show(Good, Good, Good), Showing::Good { sponsored: true });
        assert_eq!(
            show(Good, Unknown, Good),
            Showing::Good { sponsored: false }
        );
        assert_eq!(show(Watch, Watch, Good), Showing::Watch(Some(Cause::Money)));
        assert_eq!(
            show(Critical, Critical, Watch),
            Showing::Critical(Some(Cause::Money))
        );
        assert_eq!(
            show(Critical, Good, Good),
            Showing::Critical(None),
            "by hand"
        );
    }

    #[test]
    fn an_answer_turns_the_bar_at_once() {
        let good = report(Level::Good, Level::Good, Level::Good);
        let red = report(Level::Critical, Level::Critical, Level::Good);
        let live = |r, l| Showing::new(r, Some(l));
        let capacity = Showing::Critical(Some(Cause::Capacity));
        assert_eq!(live(&good, Live::Level(Level::Critical)), capacity);
        assert_eq!(
            live(&good, Live::Level(Level::Watch)),
            Showing::Watch(Some(Cause::Capacity))
        );
        // Red for money: a watch answer changes nothing, a critical one says why.
        assert_eq!(
            live(&red, Live::Level(Level::Watch)),
            Showing::Critical(Some(Cause::Money))
        );
        assert_eq!(live(&red, Live::Level(Level::Critical)), capacity);
        assert_eq!(live(&good, Live::CapHit), Showing::Paused);
        // Recovered, and an API that is fine while no file shipped.
        assert_eq!(
            live(&good, Live::Level(Level::Good)),
            Showing::Good { sponsored: true }
        );
        assert_eq!(
            live(&HealthReport::unknown(), Live::Level(Level::Good)),
            Showing::Good { sponsored: false }
        );
    }

    #[test]
    fn red_for_money_never_says_it_may_stop() {
        let money = Showing::Critical(Some(Cause::Money));
        assert_eq!(money.level(), Level::Critical);
        let words = format!("{} {}", money.name("Bear Down"), money.lead("Bear Down"));
        assert!(!words.contains("stop"), "{words}");
        assert!(words.contains("its maker pays the difference"), "{words}");
        assert!(
            Showing::Critical(None).lead("A").contains("may stop"),
            "capacity does"
        );
    }

    #[test]
    fn every_state_says_free_and_none_guilts_or_links_a_forge() {
        for state in Showing::ALL {
            for takes_money in [true, false] {
                let promise = state.promise(takes_money).unwrap_or_default();
                let text = format!("{} {} {promise}", state.name("App"), state.lead("App"));
                assert!(text.contains("free and stays free"), "{text}");
                let lower = text.to_lowercase();
                for word in ["only", "hurry", "last chance", "!", "github", "please"] {
                    assert!(!lower.contains(word), "{word:?} in {text:?}");
                }
            }
            if state != Showing::Unknown {
                let promise = state.promise(true).unwrap_or_default();
                assert!(promise.contains("every jimhillr app"), "{state:?}");
            }
        }
    }
}
