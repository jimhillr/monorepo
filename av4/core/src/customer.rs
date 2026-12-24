//! Customers: numbering, the starting values of a new one, and removal.
//!
//! Ported from `Gfi_Get_Next_Customer_Number`, `gCreateNewCustomer` and
//! `mDeleteCustomer` in `Av4_Common.bas`.

use rusqlite::Connection;

use crate::db::Result;

/// The lowest customer number not in use, from 1. A deleted customer's
/// number is handed out again.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn next_number(db: &Connection) -> Result<i64> {
    let mut statement =
        db.prepare("SELECT number FROM customers WHERE number > 0 ORDER BY number")?;
    let mut next = 1;
    for number in statement.query_map([], |row| row.get::<_, i64>(0))? {
        if number? != next {
            break;
        }
        next += 1;
    }
    Ok(next)
}

/// Adds a customer with the old program's starting values: first name
/// "New Customer", one brochure, status Active, a mailing label, the
/// processing charge on, and a 0% helper percent for each earnings type.
/// `now` is the "customer since" date, as ISO 8601 text. Returns the new
/// customer's number.
///
/// # Errors
///
/// Fails when the database cannot be written.
pub fn create(db: &mut Connection, now: &str) -> Result<i64> {
    let tx = db.transaction()?;
    let number = next_number(&tx)?;
    tx.execute(
        "INSERT INTO customers
            (number, first_name, number_of_books, status, label_flag, processing_charge, supplies, since_date)
         VALUES (?1, 'New Customer', 1, 'Active', 'Y', 'Y', 0, ?2)",
        rusqlite::params![number, now],
    )?;
    tx.execute(
        "INSERT INTO helper_percents (customer_number, earnings_type_code, earnings_percent)
         SELECT ?1, type_code, 0 FROM earnings",
        [number],
    )?;
    tx.commit()?;
    Ok(number)
}

/// How much went with a deleted customer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Deleted {
    /// Customer records (1, or 0 when there was no such customer).
    pub customers: usize,
    /// Order rows.
    pub order_rows: usize,
    /// Payments.
    pub payments: usize,
    /// Notes.
    pub notes: usize,
    /// Order comments.
    pub comments: usize,
    /// Dates to remember.
    pub dates: usize,
    /// Helper percents.
    pub helper_percents: usize,
}

/// Removes a customer and everything kept about them.
///
/// The old program left the customer's payments behind. Because a freed
/// number is handed to the next new customer, that customer then started
/// with someone else's payments. This port removes the payments too.
///
/// # Errors
///
/// Fails when the database cannot be written.
pub fn delete(db: &mut Connection, number: i64) -> Result<Deleted> {
    let tx = db.transaction()?;
    let deleted = Deleted {
        order_rows: tx.execute("DELETE FROM orders WHERE customer_number = ?1", [number])?,
        payments: tx.execute("DELETE FROM payments WHERE customer_number = ?1", [number])?,
        dates: tx.execute("DELETE FROM dates WHERE customer_number = ?1", [number])?,
        helper_percents: tx.execute(
            "DELETE FROM helper_percents WHERE customer_number = ?1",
            [number],
        )?,
        notes: tx.execute("DELETE FROM notes WHERE customer_number = ?1", [number])?,
        comments: tx.execute("DELETE FROM comments WHERE customer_number = ?1", [number])?,
        customers: tx.execute("DELETE FROM customers WHERE number = ?1", [number])?,
    };
    tx.commit()?;
    Ok(deleted)
}

/// The most customers an unregistered (evaluation) copy may hold.
pub const EVALUATION_CUSTOMER_LIMIT: i64 = 10;

/// True when the database holds more customers than an evaluation copy
/// allows (the old `EvalLimitReached`). Whether the copy is registered
/// is the caller's to check first.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn evaluation_limit_reached(db: &Connection) -> Result<bool> {
    let customers: i64 = db.query_row("SELECT COUNT(*) FROM customers", [], |row| row.get(0))?;
    Ok(customers > EVALUATION_CUSTOMER_LIMIT)
}
