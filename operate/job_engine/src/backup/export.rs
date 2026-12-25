//! Reads one database and writes the SQL file that rebuilds it.

use std::collections::BTreeMap;
use std::io::Write as _;

use flate2::Compression;
use flate2::write::GzEncoder;
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::sql::{self, PIECES, TableRead};

/// The most text one answer should hold. A database smaller than this is
/// read in one transaction.
const ANSWER_BYTES: u64 = 4 * 1024 * 1024;
/// The most a file may weigh, compressed: a Worker has 128 MB of memory.
const MAX_GZIP_BYTES: usize = 24 * 1024 * 1024;

/// One statement's rows.
pub type Rows = Vec<Vec<Value>>;

/// A database that answers queries: D1's API in the Worker, `SQLite` in the
/// tests.
#[expect(async_fn_in_trait, reason = "one thread, in the Worker and the tests")]
pub trait Source {
    /// Runs the statements in one transaction, and gives each one's rows.
    async fn read(&self, statements: &[String]) -> Result<Vec<Rows>, String>;
}

/// The rows of each statement in a `POST .../raw` answer.
///
/// # Errors
///
/// When the answer isn't a success or misses a statement's rows. The error
/// never quotes a row.
pub fn parse_raw(body: &str, statements: usize) -> Result<Vec<Rows>, String> {
    let mut v: Value =
        serde_json::from_str(body).map_err(|_| "query: the answer isn't JSON".to_owned())?;
    if v["success"].as_bool() != Some(true) {
        return Err(format!("query: Cloudflare API error: {}", v["errors"]));
    }
    let Value::Array(results) = v["result"].take() else {
        return Err("query: no results".to_owned());
    };
    if results.len() != statements {
        return Err(format!(
            "query: {} results for {statements} statements",
            results.len()
        ));
    }
    results
        .into_iter()
        .map(|mut result| {
            serde_json::from_value(result["results"]["rows"].take())
                .map_err(|_| "query: a result has no rows".to_owned())
        })
        .collect()
}

/// The body of a `POST .../raw` that runs the statements as one batch.
#[must_use]
pub fn raw_body(statements: &[String]) -> String {
    let batch: Vec<Value> = statements
        .iter()
        .map(|sql| serde_json::json!({ "sql": sql }))
        .collect();
    serde_json::json!({ "batch": batch }).to_string()
}

/// One database's file and what is in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Export {
    pub gzip: Vec<u8>,
    pub sha256: [u8; 32],
    pub one_moment: bool,
    pub rows: BTreeMap<String, u64>,
    pub left_out: BTreeMap<String, u64>,
}

impl Export {
    #[must_use]
    pub fn sha256_hex(&self) -> String {
        sql::to_hex(&self.sha256).to_ascii_lowercase()
    }
}

/// A table and what [`TableRead::measure`] said of it.
struct Measured {
    table: TableRead,
    rows: u64,
    bytes: u64,
}

/// What the schema query found.
struct Schema {
    tables: Vec<(String, TableRead)>,
    /// Views, indexes and triggers, made after the rows are in: an
    /// append-only trigger would refuse them.
    rest: Vec<String>,
}

fn text(row: &[Value], at: usize) -> Result<&str, String> {
    row.get(at)
        .and_then(Value::as_str)
        .ok_or_else(|| "query: a value isn't text".to_owned())
}

fn number(row: &[Value], at: usize) -> Result<u64, String> {
    row.get(at)
        .and_then(|v| {
            v.as_u64()
                .or_else(|| v.as_f64().filter(|f| *f >= 0.0).map(|f| f as u64))
        })
        .ok_or_else(|| "query: a value isn't a count".to_owned())
}

fn one_row(rows: &Rows) -> Result<&[Value], String> {
    match rows.as_slice() {
        [row] => Ok(row),
        _ => Err("query: a count didn't answer one row".to_owned()),
    }
}

/// The rows of a table, when they are as many as the database counted: a
/// short answer must fail the backup, never thin it.
fn all_there<'a>(table: &TableRead, answers: &'a [Rows]) -> Result<&'a Rows, String> {
    let [rows, count] = answers else {
        return Err("query: a table's rows came without their count".to_owned());
    };
    let expected = number(one_row(count)?, 0)?;
    if rows.len() as u64 != expected {
        return Err(format!(
            "{}: {} rows came back of {expected}",
            table.name,
            rows.len()
        ));
    }
    Ok(rows)
}

fn read_schema(rows: &Rows) -> Result<Schema, String> {
    let mut found = Vec::new();
    let mut rest = Vec::new();
    for row in rows {
        let (kind, name, create) = (text(row, 0)?, text(row, 1)?, text(row, 2)?);
        if kind != "table" {
            rest.push(create.to_owned());
            continue;
        }
        if create.to_ascii_uppercase().starts_with("CREATE VIRTUAL") {
            return Err(format!("{name}: a virtual table can't be backed up yet"));
        }
        let columns = text(row, 3)?.split('\n').map(str::to_owned).collect();
        found.push((name.to_owned(), create.to_owned(), columns));
    }
    let has_deletions = found
        .iter()
        .any(|(name, _, columns): &(_, _, Vec<String>)| {
            name == "product_db_deletions" && columns.iter().any(|c| c == "owner")
        });
    let tables = found
        .into_iter()
        .map(|(name, create, columns)| {
            let table = TableRead::new(&name, columns, &create, has_deletions);
            (create, table)
        })
        .collect();
    Ok(Schema { tables, rest })
}

/// The SQL file as it grows, compressed.
struct File {
    gzip: GzEncoder<Vec<u8>>,
}

impl File {
    fn line(&mut self, sql: &str) -> Result<(), String> {
        writeln!(self.gzip, "{sql}").map_err(|e| format!("compressing: {e}"))?;
        if self.gzip.get_ref().len() > MAX_GZIP_BYTES {
            return Err("the backup is too big for the job's memory".to_owned());
        }
        Ok(())
    }

    fn rows(&mut self, table: &TableRead, rows: &Rows, skip: usize) -> Result<(), String> {
        for row in rows {
            let literals = row
                .iter()
                .skip(skip)
                .map(|v| v.as_str().ok_or("query: a value isn't text"))
                .collect::<Result<Vec<_>, _>>()?;
            if literals.len() != table.columns.len() {
                return Err(format!("{}: a row has missing columns", table.name));
            }
            self.line(table.insert(&literals)?.trim_end())?;
        }
        Ok(())
    }
}

/// Tables read whole, grouped so each answer stays small. A table too big
/// for one answer is on its own.
fn groups(tables: &[Measured]) -> Vec<Vec<&Measured>> {
    let mut groups: Vec<Vec<&Measured>> = Vec::new();
    // What the last group still has room for; nothing joins a big table.
    let mut room: Option<u64> = None;
    for table in tables {
        let left = room.and_then(|room| room.checked_sub(table.bytes));
        if left.is_some()
            && let Some(group) = groups.last_mut()
        {
            group.push(table);
            room = left;
        } else {
            groups.push(vec![table]);
            room = ANSWER_BYTES.checked_sub(table.bytes);
        }
    }
    groups
}

/// Reads a table in pages by row ID, so a row written or deleted meanwhile
/// never makes a page skip another.
async fn read_pages<S: Source>(
    source: &S,
    file: &mut File,
    measured: &Measured,
) -> Result<u64, String> {
    let table = &measured.table;
    if table.without_rowid {
        return Err(format!(
            "{}: a table this big needs row IDs to be read in pages",
            table.name
        ));
    }
    let average = (measured.bytes / measured.rows.max(1)).max(1);
    let limit = (ANSWER_BYTES / average).max(1);
    let (mut after, mut total) = (None, 0u64);
    loop {
        let asks = [table.page(after, limit), table.count(after, Some(limit))];
        let answers = source.read(&asks).await?;
        let rows = all_there(table, &answers)?;
        file.rows(table, rows, 1)?;
        total += rows.len() as u64;
        match rows.last() {
            Some(last) if rows.len() as u64 >= limit => {
                let id = text(last, 0)?.parse();
                after = Some(id.map_err(|_| "query: a row ID isn't a number")?);
            }
            _ => return Ok(total),
        }
    }
}

/// The SHA-256 of some bytes.
#[must_use]
pub fn digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// Backs up one database.
///
/// # Errors
///
/// When it can't be read, or holds something the file couldn't put back
/// exactly: a backup that isn't whole is reported, never kept.
pub async fn export<S: Source>(source: &S, title: &str) -> Result<Export, String> {
    let answers = source.read(&[sql::SCHEMA.to_owned()]).await?;
    let schema = read_schema(answers.first().ok_or("query: no answer")?)?;
    if schema.tables.is_empty() {
        return Err("the database has no tables".to_owned());
    }
    let mut out = Export {
        gzip: Vec::new(),
        sha256: [0; 32],
        one_moment: false,
        rows: BTreeMap::new(),
        left_out: BTreeMap::new(),
    };
    let mut file = File {
        gzip: GzEncoder::new(Vec::new(), Compression::default()),
    };
    file.line(&format!("-- {title}"))?;
    file.line("PRAGMA defer_foreign_keys=TRUE;")?;
    for (create, _) in &schema.tables {
        file.line(&format!("{create};"))?;
    }
    file.line(&format!(
        "CREATE TABLE {PIECES} (n INTEGER PRIMARY KEY, piece BLOB NOT NULL);"
    ))?;

    let asks: Vec<String> = schema.tables.iter().map(|(_, t)| t.measure()).collect();
    let answers = source.read(&asks).await?;
    let mut tables = Vec::new();
    for ((_, table), rows) in schema.tables.iter().zip(&answers) {
        let row = one_row(rows)?;
        let (kept, all) = (number(row, 0)?, number(row, 1)?);
        if number(row, 3)? > 0 {
            return Err(format!(
                "{}: text with a zero byte can't be written as SQL",
                table.name
            ));
        }
        if all > kept {
            out.left_out.insert(table.name.clone(), all - kept);
        }
        tables.push(Measured {
            table: table.clone(),
            rows: kept,
            bytes: number(row, 2)?,
        });
    }

    let groups = groups(&tables);
    out.one_moment = groups.len() == 1 && tables.iter().all(|t| t.bytes <= ANSWER_BYTES);
    for group in groups {
        if let [big] = group.as_slice()
            && big.bytes > ANSWER_BYTES
        {
            let rows = read_pages(source, &mut file, big).await?;
            out.rows.insert(big.table.name.clone(), rows);
            continue;
        }
        let asks: Vec<String> = group
            .iter()
            .flat_map(|m| [m.table.all_rows(), m.table.count(None, None)])
            .collect();
        let answers = source.read(&asks).await?;
        if answers.len() != asks.len() {
            return Err("query: a table's answer is missing".to_owned());
        }
        for (measured, answers) in group.iter().zip(answers.chunks(2)) {
            let rows = all_there(&measured.table, answers)?;
            file.rows(&measured.table, rows, 0)?;
            out.rows
                .insert(measured.table.name.clone(), rows.len() as u64);
        }
    }

    file.line(&format!("DROP TABLE {PIECES};"))?;
    if schema
        .tables
        .iter()
        .any(|(create, _)| create.to_ascii_uppercase().contains("AUTOINCREMENT"))
    {
        let answers = source.read(&[sql::SEQUENCES.to_owned()]).await?;
        file.line("DELETE FROM sqlite_sequence;")?;
        for row in answers.first().ok_or("query: no answer")? {
            file.line(&format!(
                "INSERT INTO sqlite_sequence VALUES({},{});",
                text(row, 0)?,
                text(row, 1)?
            ))?;
        }
    }
    for create in &schema.rest {
        file.line(&format!("{create};"))?;
    }
    file.line("-- end of backup")?;
    out.gzip = file
        .gzip
        .finish()
        .map_err(|e| format!("compressing: {e}"))?;
    out.sha256 = digest(&out.gzip);
    Ok(out)
}
