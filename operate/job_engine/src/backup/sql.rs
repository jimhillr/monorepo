//! The queries that read a database, and the statements that rebuild it.
//!
//! `SQLite`'s own `quote()` writes every value as the literal that makes it
//! again (whole numbers, reals, text and blobs alike), so nothing is
//! rounded or re-encoded on the way through JSON.

use std::fmt::Write as _;

/// The most one statement may be when a file is loaded into D1 (100 KB).
const MAX_STATEMENT: usize = 100_000;
/// Literals are split until a row's statement is under this.
const ROW_LIMIT: usize = MAX_STATEMENT - 10_000;
/// Bytes of a long value in one piece: two hex digits each.
const PIECE_BYTES: usize = 40_000;
/// A literal shorter than this is never worth splitting.
const SHORT: usize = 1_000;
/// Where a long value waits, in pieces, for the row that needs it. The
/// file makes this table and drops it again.
pub const PIECES: &str = "_backup_pieces";

/// Everything the schema holds but `SQLite`'s and Cloudflare's own tables,
/// with each table's columns, one per line.
pub const SCHEMA: &str = "SELECT type, name, sql, \
    (SELECT group_concat(name, char(10)) FROM pragma_table_info(m.name)) \
    FROM sqlite_master m WHERE sql IS NOT NULL \
    AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\' \
    AND name NOT LIKE '\\_cf\\_%' ESCAPE '\\' ORDER BY rowid";

/// The counters behind `AUTOINCREMENT`.
pub const SEQUENCES: &str = "SELECT quote(name), quote(seq) FROM sqlite_sequence";

/// An identifier, quoted.
#[must_use]
pub fn ident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// A table and what may be read from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableRead {
    pub name: String,
    pub columns: Vec<String>,
    pub without_rowid: bool,
    /// Only rows of people who haven't deleted their account (PRIV-401).
    keep: String,
}

/// `product_db`'s list of accounts being deleted.
const DELETIONS: &str = "product_db_deletions";

impl TableRead {
    /// `has_deletions`: the database has `product_db`'s deletion records.
    ///
    /// Rows are left out two ways, so a new table needs no entry anywhere:
    /// every table with `product_db`'s `deleted_at` column leaves out the
    /// rows it marks, and every table with a `sub` column leaves out the
    /// accounts waiting to be erased (Blue Eel's parked access rows). A
    /// `_history` table is the record of consent, which outlives the
    /// account on purpose.
    #[must_use]
    pub fn new(name: &str, columns: Vec<String>, schema: &str, has_deletions: bool) -> Self {
        let has = |column: &str| columns.iter().any(|c| c == column);
        let mut keep = Vec::new();
        if has("deleted_at") {
            keep.push("\"deleted_at\" IS NULL".to_owned());
        }
        if has_deletions && has("sub") && !name.ends_with("_history") {
            keep.push(format!(
                "(\"sub\" IS NULL OR \"sub\" NOT IN \
                 (SELECT owner FROM {DELETIONS} WHERE owner IS NOT NULL))"
            ));
        }
        if keep.is_empty() {
            keep.push("1".to_owned());
        }
        Self {
            name: name.to_owned(),
            without_rowid: schema.to_ascii_uppercase().contains("WITHOUT ROWID"),
            keep: keep.join(" AND "),
            columns,
        }
    }

    /// One column as the literal that makes it again. A deletion record
    /// keeps its fingerprint of the account, which is what a restore
    /// matches (PRIV-402), and not the account's ID.
    fn literal(&self, column: &str) -> String {
        if self.name == DELETIONS && column == "owner" {
            "'NULL'".to_owned()
        } else {
            format!("quote({})", ident(column))
        }
    }

    /// Rows to keep, all rows, bytes of the kept literals, and how many
    /// text values hold a zero byte, which `quote()` would cut short.
    #[must_use]
    pub fn measure(&self) -> String {
        let mut bytes = String::from("0");
        let mut zeros = String::from("0");
        for column in &self.columns {
            let id = ident(column);
            let _ = write!(bytes, "+length({})", self.literal(column));
            let _ = write!(zeros, "+(typeof({id})='text' AND instr({id},char(0))>0)");
        }
        format!(
            "SELECT count(*), (SELECT count(*) FROM {table}), \
             CAST(total({bytes}) AS INTEGER), CAST(total({zeros}) AS INTEGER) \
             FROM {table} WHERE {keep}",
            table = ident(&self.name),
            keep = self.keep,
        )
    }

    fn literals(&self) -> String {
        self.columns
            .iter()
            .map(|c| self.literal(c))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Every row at once.
    #[must_use]
    pub fn all_rows(&self) -> String {
        let order = if self.without_rowid {
            ""
        } else {
            " ORDER BY rowid"
        };
        format!(
            "SELECT {} FROM {} WHERE {}{order}",
            self.literals(),
            ident(&self.name),
            self.keep
        )
    }

    /// The next `limit` rows after a row ID, each led by its own.
    #[must_use]
    pub fn page(&self, after: Option<i64>, limit: u64) -> String {
        let after = after.map_or_else(String::new, |id| format!(" AND rowid > {id}"));
        format!(
            "SELECT CAST(rowid AS TEXT), {} FROM {} WHERE {}{after} ORDER BY rowid LIMIT {limit}",
            self.literals(),
            ident(&self.name),
            self.keep
        )
    }

    /// How many rows [`Self::all_rows`] must answer, or the [`Self::page`]
    /// after a row ID when there is a `limit`. Asked in the same transaction
    /// as the rows, so a live database can't change between the two.
    #[must_use]
    pub fn count(&self, after: Option<i64>, limit: Option<u64>) -> String {
        let after = after.map_or_else(String::new, |id| format!(" AND rowid > {id}"));
        let limit = limit.map_or_else(String::new, |n| format!(" LIMIT {n}"));
        format!(
            "SELECT count(*) FROM (SELECT 1 FROM {} WHERE {}{after}{limit})",
            ident(&self.name),
            self.keep
        )
    }

    /// The statements that put one row back.
    ///
    /// # Errors
    ///
    /// When a row can't be made short enough to load.
    pub fn insert(&self, literals: &[&str]) -> Result<String, String> {
        let columns: Vec<String> = self.columns.iter().map(|c| ident(c)).collect();
        let head = format!(
            "INSERT INTO {} ({}) VALUES(",
            ident(&self.name),
            columns.join(",")
        );
        let mut values: Vec<String> = literals.iter().map(|l| (*l).to_owned()).collect();
        let mut pieces = String::new();
        let mut n = 0u32;
        while head.len() + values.iter().map(|v| v.len() + 1).sum::<usize>() > ROW_LIMIT {
            let longest = values
                .iter_mut()
                .max_by_key(|v| v.len())
                .filter(|v| v.len() > SHORT)
                .ok_or_else(|| format!("{}: a row is too long to load again", self.name))?;
            *longest = split(longest, &mut pieces, &mut n)?;
        }
        let mut out = pieces;
        let _ = writeln!(out, "{head}{});", values.join(","));
        if n > 0 {
            let _ = writeln!(out, "DELETE FROM {PIECES};");
        }
        Ok(out)
    }
}

/// Writes one long literal to `pieces` and returns the expression that puts
/// it together again.
fn split(literal: &str, pieces: &mut String, n: &mut u32) -> Result<String, String> {
    let first = *n + 1;
    let (hex, kind) = if let Some(hex) = literal
        .strip_prefix("X'")
        .and_then(|rest| rest.strip_suffix('\''))
    {
        (hex.to_owned(), "BLOB")
    } else if let Some(text) = literal
        .strip_prefix('\'')
        .and_then(|rest| rest.strip_suffix('\''))
    {
        (to_hex(text.replace("''", "'").as_bytes()), "TEXT")
    } else {
        return Err("a long value is neither text nor a blob".to_owned());
    };
    for piece in hex.as_bytes().chunks(PIECE_BYTES * 2) {
        *n += 1;
        let _ = writeln!(
            pieces,
            "INSERT INTO {PIECES} VALUES({n},X'{}');",
            String::from_utf8_lossy(piece)
        );
    }
    Ok(format!(
        "(SELECT CAST(group_concat(piece,'') AS {kind}) FROM \
         (SELECT piece FROM {PIECES} WHERE n BETWEEN {first} AND {n} ORDER BY n))"
    ))
}

/// Bytes as uppercase hex.
#[must_use]
pub fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(out, "{b:02X}");
    }
    out
}
