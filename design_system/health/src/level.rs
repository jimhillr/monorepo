//! Levels, modes and feature classes (decision 0004 points 1 and 5).

/// A product's health, shown by the runway bar's colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Level {
    /// Green: money for `low_months` or more and every meter under 70%.
    Good,
    /// Yellow: money for 1 to `low_months`, or a meter at 70% projected.
    Watch,
    /// Red: money under a month or `out`, a meter at 90%, or a cap hit.
    Critical,
    /// Neutral: no data shipped, data older than 3 days, or a level this
    /// version doesn't know.
    #[default]
    Unknown,
}

impl Level {
    /// Every level, worst last.
    pub const ALL: [Self; 4] = [Self::Unknown, Self::Good, Self::Watch, Self::Critical];

    /// The level's name in a health report and the header.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Good => "good",
            Self::Watch => "watch",
            Self::Critical => "critical",
            Self::Unknown => "unknown",
        }
    }

    /// Reads a level from a health report or the `x-jimhillr-health`
    /// header. Anything it doesn't know reads as `Unknown`.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        match text.trim() {
            "good" => Self::Good,
            "watch" => Self::Watch,
            "critical" => Self::Critical,
            _ => Self::Unknown,
        }
    }

    const fn rank(self) -> u8 {
        match self {
            Self::Unknown => 0,
            Self::Good => 1,
            Self::Watch => 2,
            Self::Critical => 3,
        }
    }

    /// The worse of two levels. `Unknown` loses to any known level, so a
    /// missing half doesn't hide the other.
    #[must_use]
    pub const fn worse(self, other: Self) -> Self {
        if other.rank() > self.rank() {
            other
        } else {
            self
        }
    }

    /// The mode a **capacity** level (or Jim's manual level) puts a
    /// product in. Never call it with the money level: money alone slows
    /// nothing (decision 0004, Jim's answer).
    #[must_use]
    pub const fn mode(self) -> Mode {
        match self {
            Self::Watch => Mode::Conserve,
            Self::Critical => Mode::Shed,
            Self::Good | Self::Unknown => Mode::Normal,
        }
    }
}

/// How hard a product holds back, from its capacity level.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Mode {
    /// Everything runs.
    #[default]
    Normal,
    /// `optional` features slow or stop; nobody is refused.
    Conserve,
    /// `optional` off, `standard` rate-limited, `essential` untouched.
    Shed,
}

impl Mode {
    /// The mode's name in a health report.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Conserve => "conserve",
            Self::Shed => "shed",
        }
    }

    /// Reads a mode. Anything it doesn't know reads as `None`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim() {
            "normal" => Some(Self::Normal),
            "conserve" => Some(Self::Conserve),
            "shed" => Some(Self::Shed),
            _ => None,
        }
    }
}

/// How much a feature matters, from the app's `docs/degradation.toml`
/// (DEG-103).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Class {
    /// Never shed: sign-in, deleting or exporting your data, privacy and
    /// safety, the money page, saving your own work (DEG-102).
    Essential,
    /// Rate-limited in shed mode.
    Standard,
    /// Slowed in conserve mode, off in shed mode.
    Optional,
}

impl Class {
    /// The class's name in `degradation.toml`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Essential => "essential",
            Self::Standard => "standard",
            Self::Optional => "optional",
        }
    }

    /// Reads a class. Anything it doesn't know reads as `None`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim() {
            "essential" => Some(Self::Essential),
            "standard" => Some(Self::Standard),
            "optional" => Some(Self::Optional),
            _ => None,
        }
    }

    /// What a feature of this class does in a mode (the table in
    /// decision 0004 point 5).
    #[must_use]
    pub const fn treatment(self, mode: Mode) -> Treatment {
        match (self, mode) {
            (Self::Essential, _) | (Self::Standard | Self::Optional, Mode::Normal) => {
                Treatment::Full
            }
            (Self::Standard, Mode::Conserve) => Treatment::Full,
            (Self::Optional, Mode::Conserve) => Treatment::Slowed,
            (Self::Standard, Mode::Shed) => Treatment::RateLimited,
            (Self::Optional, Mode::Shed) => Treatment::Off,
        }
    }
}

/// What happens to one feature in one mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Treatment {
    /// Runs as usual.
    Full,
    /// Runs less often or lighter (poll less, no prefetch, smaller images).
    Slowed,
    /// Limited per route, per signed-in account or per site pass, never
    /// per IP (DEG-101); over the limit it answers 429.
    RateLimited,
    /// Off; a request answers 503.
    Off,
}

#[cfg(test)]
mod tests {
    use super::{Class, Level, Mode, Treatment};

    #[test]
    fn level_names_round_trip() {
        for level in Level::ALL {
            assert_eq!(Level::parse(level.as_str()), level, "{level:?}");
        }
        assert_eq!(Level::parse(" critical\n"), Level::Critical);
    }

    #[test]
    fn unknown_level_names_read_as_unknown() {
        for text in ["", "red", "Good", "CRITICAL", "paused"] {
            assert_eq!(Level::parse(text), Level::Unknown, "{text:?}");
        }
    }

    #[test]
    fn worse_picks_the_worse_and_unknown_loses() {
        assert_eq!(Level::Good.worse(Level::Watch), Level::Watch);
        assert_eq!(Level::Critical.worse(Level::Watch), Level::Critical);
        assert_eq!(Level::Unknown.worse(Level::Good), Level::Good);
        assert_eq!(Level::Good.worse(Level::Unknown), Level::Good);
        assert_eq!(Level::Unknown.worse(Level::Unknown), Level::Unknown);
    }

    #[test]
    fn capacity_level_sets_the_mode() {
        assert_eq!(Level::Good.mode(), Mode::Normal);
        assert_eq!(Level::Unknown.mode(), Mode::Normal);
        assert_eq!(Level::Watch.mode(), Mode::Conserve);
        assert_eq!(Level::Critical.mode(), Mode::Shed);
    }

    #[test]
    fn mode_and_class_names_round_trip() {
        for mode in [Mode::Normal, Mode::Conserve, Mode::Shed] {
            assert_eq!(Mode::parse(mode.as_str()), Some(mode));
        }
        for class in [Class::Essential, Class::Standard, Class::Optional] {
            assert_eq!(Class::parse(class.as_str()), Some(class));
        }
        assert_eq!(Mode::parse("paused"), None);
        assert_eq!(Class::parse("nice-to-have"), None);
    }

    #[test]
    fn essentials_run_in_every_mode() {
        for mode in [Mode::Normal, Mode::Conserve, Mode::Shed] {
            assert_eq!(Class::Essential.treatment(mode), Treatment::Full);
        }
    }

    #[test]
    fn treatment_follows_the_decision_table() {
        assert_eq!(Class::Standard.treatment(Mode::Normal), Treatment::Full);
        assert_eq!(Class::Standard.treatment(Mode::Conserve), Treatment::Full);
        assert_eq!(
            Class::Standard.treatment(Mode::Shed),
            Treatment::RateLimited
        );
        assert_eq!(Class::Optional.treatment(Mode::Normal), Treatment::Full);
        assert_eq!(Class::Optional.treatment(Mode::Conserve), Treatment::Slowed);
        assert_eq!(Class::Optional.treatment(Mode::Shed), Treatment::Off);
    }
}
