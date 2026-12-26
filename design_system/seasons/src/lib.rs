//! Which season or special day a date is in, and how an app's header marks
//! it (`design_system` decision 0006). The look is `css/seasons.css`.
//!
//! ```
//! use design_system_seasons::Occasion;
//!
//! assert_eq!(Occasion::on(12, 24), Occasion::Winter);
//! assert_eq!(Occasion::on(2, 14), Occasion::ValentinesDay);
//! ```

mod shape;
pub use shape::Shape;

/// The class on the layer that holds the pieces.
pub const SEASONAL_CLASS: &str = "ds-seasonal";

/// How many pieces a header gets. `css/seasons.css` places each one.
pub const PIECES: usize = 14;

/// A season, or a special day inside one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Occasion {
    Winter,
    Spring,
    Summer,
    Autumn,
    /// New Year's Eve and New Year's Day.
    NewYear,
    ValentinesDay,
    IndependenceDay,
    Halloween,
}

impl Occasion {
    /// Every occasion, seasons first.
    pub const ALL: [Self; 8] = [
        Self::Winter,
        Self::Spring,
        Self::Summer,
        Self::Autumn,
        Self::NewYear,
        Self::ValentinesDay,
        Self::IndependenceDay,
        Self::Halloween,
    ];

    /// The occasion on a date, `month` and `day` counted from 1. A special
    /// day wins over its season. Seasons are the northern hemisphere's,
    /// in whole months.
    #[must_use]
    pub const fn on(month: u32, day: u32) -> Self {
        match (month, day) {
            (12, 31) | (1, 1) => Self::NewYear,
            (2, 14) => Self::ValentinesDay,
            (7, 4) => Self::IndependenceDay,
            (10, 31) => Self::Halloween,
            (3..=5, _) => Self::Spring,
            (6..=8, _) => Self::Summer,
            (9..=11, _) => Self::Autumn,
            _ => Self::Winter,
        }
    }

    /// The end of its own class (`ds-seasonal-winter`), for a theme that
    /// wants to restyle one.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Winter => "winter",
            Self::Spring => "spring",
            Self::Summer => "summer",
            Self::Autumn => "autumn",
            Self::NewYear => "new-year",
            Self::ValentinesDay => "valentines-day",
            Self::IndependenceDay => "independence-day",
            Self::Halloween => "halloween",
        }
    }

    /// The shape its pieces have.
    #[must_use]
    pub const fn shape(self) -> Shape {
        match self {
            Self::Winter => shape::SNOWFLAKE,
            Self::Spring => shape::PETAL,
            Self::Summer => shape::SUN,
            Self::Autumn => shape::LEAF,
            Self::NewYear => shape::SPARK,
            Self::ValentinesDay => shape::HEART,
            Self::IndependenceDay => shape::BURST,
            Self::Halloween => shape::BAT,
        }
    }
}

/// The layer as HTML, for a page without Dioxus. Only a page that knows
/// today's date when it is shown may use it, never one built ahead.
#[must_use]
pub fn seasonal_html(occasion: Occasion) -> String {
    let Shape { path, fill, stroke } = occasion.shape();
    let piece = format!(
        "<span><svg viewBox=\"0 0 12 12\" fill=\"{fill}\" stroke=\"{stroke}\"><path d=\"{path}\"/></svg></span>"
    );
    format!(
        "<div class=\"{SEASONAL_CLASS} {SEASONAL_CLASS}-{}\" aria-hidden=\"true\">{}</div>",
        occasion.as_str(),
        piece.repeat(PIECES)
    )
}

#[cfg(test)]
mod tests;
