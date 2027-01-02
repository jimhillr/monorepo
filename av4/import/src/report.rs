//! What an import did, to show the person who ran it.

use std::fmt;

/// How many rows of one table were read and kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableCount {
    /// The table, by its name in the original.
    pub table: &'static str,
    /// Rows in the file.
    pub read: usize,
    /// Rows in the new database.
    pub written: usize,
}

/// Something the person should be told after an import.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    /// Card details were on file for this many customers and were not
    /// brought over.
    CardDetailsLeftOut(usize),
    /// The original's reminder after upgrading a layout before 3.
    SetLastCampaignOfYear,
    /// Baseline product prices were set to zero, as asked.
    BaselinePricesZeroed,
    /// Baseline regular prices were set to the prices on file.
    BaselinePricesKept,
    /// Some order rows had no delivered mark and were marked delivered.
    OrdersMarkedDelivered,
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CardDetailsLeftOut(customers) => write!(
                f,
                "Card details were on file for {customers} customer(s). They were not brought \
                 over, because this version of AV4 does not keep card details yet. Keep your \
                 old database file: nothing in it was changed."
            ),
            // The four below are the original's own words.
            Self::SetLastCampaignOfYear => f.write_str(
                "When upgrade completes, go to Main Menu/Options and set the 'Last C# of Year' \
                 on TAB 2.",
            ),
            Self::BaselinePricesZeroed => {
                f.write_str("The baseline products prices have been set to zero.")
            }
            Self::BaselinePricesKept => f.write_str(
                "The baseline products prices has been set to the price currently on file.",
            ),
            Self::OrdersMarkedDelivered => f.write_str(
                "Due to upgrade requirements some or all delivery flags have been set to DELIVERED.",
            ),
        }
    }
}

/// What an import did. It holds counts only, never a value from a row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// The layout the file had.
    pub layout: i64,
    /// Rows read and kept, table by table.
    pub tables: Vec<TableCount>,
    /// Order rows left out because an earlier row had the same key, as
    /// the original's upgrade left them out.
    pub duplicate_order_rows: usize,
    /// Product rows left out because an earlier row had the same
    /// campaign and catalog number, as the original's upgrade left them
    /// out.
    pub duplicate_product_rows: usize,
    /// Payments given the next free number because the original's
    /// numbering would have used one twice.
    pub payments_renumbered: usize,
    /// Money and percent values the original's upgrade rounded to two
    /// decimals.
    pub values_rounded: usize,
    /// Orders whose grand total was checked against the file.
    pub orders_checked: usize,
    /// Customers whose balance was checked against the file.
    pub customers_checked: usize,
    /// What to tell the person.
    pub notes: Vec<Note>,
}
