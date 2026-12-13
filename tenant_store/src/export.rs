//! One tenant's tables and rows out of a dump of the shared database
//! (decision 0021 item 5), for `chores tenant-export`.
//!
//! The dump is what `wrangler d1 export` writes: `CREATE` statements, then
//! one `INSERT` per row. The export keeps:
//!
//! - tables whose first column is `tenant` (every [`crate::Table`]), with
//!   only the tenant's rows, and `tenant_usage`'s rows for the tenant;
//! - tables named `<tenant>_...`, which hold only that tenant's data (the
//!   access tables of `auth_sdk_authz`), with every row;
//! - their indexes and triggers.
//!
//! Every other table (other tenants' tables, `d1_migrations`, D1's own) is
//! left out and named in [`Export::skipped`]. Running the result in an
//! empty database builds the same tables with the tenant's rows.

use std::collections::BTreeMap;

use crate::Tenant;
use crate::schema::TENANT_COLUMN;

/// The tenant's part of a dump.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Export {
    /// SQL that builds the tenant's tables and rows.
    pub sql: String,
    /// The tables kept, and how many rows of each.
    pub tables: BTreeMap<String, usize>,
    /// The tables left out.
    pub skipped: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Keep {
    /// Rows whose `tenant` is the tenant.
    TenantRows,
    /// Every row: the table is the tenant's alone.
    All,
}

/// Picks `tenant`'s tables and rows out of `dump`.
///
/// # Errors
///
/// A row of a kept table that can't be read, so nothing is half exported.
pub fn export(dump: &str, tenant: &Tenant) -> Result<Export, String> {
    let mut kept: BTreeMap<String, Keep> = BTreeMap::new();
    let mut out = Export {
        sql: format!(
            "-- Tenant `{tenant}` from the jimhillr-products database (decision 0021),\n\
             -- written by `chores tenant-export`. Run it in an empty database.\n"
        ),
        tables: BTreeMap::new(),
        skipped: Vec::new(),
    };
    for statement in statements(dump) {
        let upper = statement.to_ascii_uppercase();
        let keep = if upper.starts_with("CREATE TABLE") {
            let Some((name, rest)) = after_keyword_name(statement, "TABLE") else {
                continue;
            };
            let keep = if name.starts_with(&format!("{tenant}_")) {
                Some(Keep::All)
            } else if first_column(rest).as_deref() == Some(TENANT_COLUMN) {
                Some(Keep::TenantRows)
            } else {
                None
            };
            if let Some(k) = keep {
                kept.insert(name.clone(), k);
                out.tables.insert(name, 0);
                true
            } else {
                out.skipped.push(name);
                false
            }
        } else if upper.starts_with("CREATE INDEX")
            || upper.starts_with("CREATE UNIQUE INDEX")
            || upper.starts_with("CREATE TRIGGER")
        {
            on_table(statement).is_some_and(|t| kept.contains_key(&t))
        } else if upper.starts_with("INSERT INTO") {
            let Some((name, rest)) = after_keyword_name(statement, "INTO") else {
                continue;
            };
            let keep = match kept.get(&name) {
                Some(Keep::All) => true,
                Some(Keep::TenantRows) => {
                    row_tenant(rest)
                        .ok_or_else(|| format!("can't read the tenant of a row of `{name}`"))?
                        == tenant.as_str()
                }
                None => false,
            };
            if keep && let Some(n) = out.tables.get_mut(&name) {
                *n += 1;
            }
            keep
        } else {
            upper.starts_with("PRAGMA DEFER_FOREIGN_KEYS")
        };
        if keep {
            out.sql.push_str(statement.trim());
            out.sql.push_str(";\n");
        }
    }
    Ok(out)
}

/// Splits on `;` outside quotes and comments.
fn statements(dump: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let bytes = dump.as_bytes();
    let (mut start, mut i) = (0, 0);
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None => match b {
                b'\'' | b'"' | b'`' => quote = Some(b),
                b'[' => quote = Some(b']'),
                b'-' if bytes.get(i + 1) == Some(&b'-') => {
                    while i < bytes.len() && bytes[i] != b'\n' {
                        i += 1;
                    }
                    if dump[start..i].trim().starts_with("--") {
                        start = i;
                    }
                }
                b';' if in_trigger_body(&dump[start..i]) => {}
                b';' => {
                    let s = dump[start..i].trim();
                    if !s.is_empty() {
                        out.push(s);
                    }
                    start = i + 1;
                }
                _ => {}
            },
        }
        i += 1;
    }
    let s = dump[start.min(dump.len())..].trim();
    if !s.is_empty() && !s.starts_with("--") {
        out.push(s);
    }
    out
}

/// Inside a `CREATE TRIGGER`'s `BEGIN ... END`, whose statements end with
/// `;` too: the trigger ends at the `;` after `END`.
fn in_trigger_body(segment: &str) -> bool {
    let upper = segment.trim().to_ascii_uppercase();
    upper.starts_with("CREATE TRIGGER") && !upper.ends_with("END")
}

/// The name after `keyword` (skipping `IF NOT EXISTS`), unquoted, and the
/// text after it.
fn after_keyword_name<'a>(statement: &'a str, keyword: &str) -> Option<(String, &'a str)> {
    let upper = statement.to_ascii_uppercase();
    let at = upper.find(keyword)? + keyword.len();
    let mut rest = statement[at..].trim_start();
    let rest_upper = rest.to_ascii_uppercase();
    if rest_upper.starts_with("IF NOT EXISTS") {
        rest = rest["IF NOT EXISTS".len()..].trim_start();
    }
    name(rest)
}

/// A name, plain or quoted, and the text after it.
fn name(text: &str) -> Option<(String, &str)> {
    let close = match text.chars().next()? {
        '"' => '"',
        '`' => '`',
        '[' => ']',
        _ => {
            let end = text
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(text.len());
            return (end > 0).then(|| (text[..end].to_owned(), &text[end..]));
        }
    };
    let end = text[1..].find(close)? + 1;
    Some((text[1..end].to_owned(), &text[end + 1..]))
}

/// The first column's name in `(col TYPE, ...)`.
fn first_column(rest: &str) -> Option<String> {
    let inside = rest.trim_start().strip_prefix('(')?.trim_start();
    name(inside).map(|(n, _)| n)
}

/// The table after ` ON `.
fn on_table(statement: &str) -> Option<String> {
    let at = statement.to_ascii_uppercase().find(" ON ")? + 4;
    name(statement[at..].trim_start()).map(|(n, _)| n)
}

/// The `tenant` value of `[(cols)] VALUES (...)`: by name when the columns
/// are listed, else the first value.
fn row_tenant(rest: &str) -> Option<String> {
    let rest = rest.trim_start();
    let (index, values) = if rest.starts_with('(') {
        let close = rest.find(')')?;
        let names = split_top(&rest[1..close]);
        let index = names
            .iter()
            .position(|n| name(n.trim()).is_some_and(|(n, _)| n == TENANT_COLUMN))?;
        (index, &rest[close + 1..])
    } else {
        (0, rest)
    };
    let values = values.trim_start();
    if !values.to_ascii_uppercase().starts_with("VALUES") {
        return None;
    }
    let inner = values["VALUES".len()..].trim_start().strip_prefix('(')?;
    let inner = inner.trim_end().strip_suffix(')')?;
    let literal = split_top(inner).get(index)?.trim().to_owned();
    let text = literal.strip_prefix('\'')?.strip_suffix('\'')?;
    Some(text.replace("''", "'"))
}

/// Splits on commas outside quotes and parentheses.
fn split_top(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut start) = (0i32, 0);
    let mut quote: Option<char> = None;
    for (i, c) in text.char_indices() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None => match c {
                '\'' | '"' | '`' => quote = Some(c),
                '(' => depth += 1,
                ')' => depth -= 1,
                ',' if depth == 0 => {
                    out.push(&text[start..i]);
                    start = i + 1;
                }
                _ => {}
            },
        }
    }
    out.push(&text[start..]);
    out
}
