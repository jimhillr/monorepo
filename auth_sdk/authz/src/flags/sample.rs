//! The `sample` row rule (decision 0007 item 6): a persona session reads
//! and writes only rows marked `sample`, and a real session never does,
//! so a persona never reaches a real person's data, consent, grants or
//! payments.
//!
//! An app's tables that a persona can reach carry
//! `sample INTEGER NOT NULL DEFAULT 0`, and every query on them filters on
//! it with `product_db`:
//!
//! ```ignore
//! let session = resolved.session();
//! Select::all(&LEARNERS).filter(SAMPLE_COLUMN, Op::Eq, session.sample_value());
//! Insert::row(&LEARNERS).value(SAMPLE_COLUMN, session.sample_value());
//! ```

/// The column every persona-reachable table carries: 1 for sample rows.
pub const SAMPLE_COLUMN: &str = "sample";

/// Whose data a request may touch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Session {
    /// The account as it is: real rows only.
    Real,
    /// A persona: sample rows only.
    Persona {
        key: String,
        /// The sample-data set to load for it, if any.
        sample: Option<String>,
    },
}

impl Session {
    /// The value of [`SAMPLE_COLUMN`] this session reads and writes.
    #[must_use]
    pub fn sample_value(&self) -> i64 {
        i64::from(self.is_persona())
    }

    /// Whether this is a persona session.
    #[must_use]
    pub fn is_persona(&self) -> bool {
        matches!(self, Self::Persona { .. })
    }

    /// Whether this session may read or write a row, by its `sample` mark.
    #[must_use]
    pub fn may_touch(&self, row_is_sample: bool) -> bool {
        row_is_sample == self.is_persona()
    }
}
