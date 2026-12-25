//! The made-up rows the trial writes, the damage it does to them, and the
//! query that says whether two databases hold the same.

/// One size the trial is run at. Sizes add up: each starts from the last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub label: &'static str,
    /// Rows in `people` once grown to this size.
    pub rows: u32,
    /// Characters in the `body` of each row this size adds.
    pub body: u32,
}

/// Few, wide rows, so that the whole trial writes about 50,000 rows and
/// stays inside a day's free allowance (100,000).
pub const SIZES: [Size; 3] = [
    Size {
        label: "10 MB",
        rows: 2_000,
        body: 5_000,
    },
    Size {
        label: "100 MB",
        rows: 3_800,
        body: 50_000,
    },
    Size {
        label: "1 GB",
        rows: 21_800,
        body: 50_000,
    },
];

/// Characters written by one statement, well inside the 30 seconds one gets.
const PER_STATEMENT: u32 = 5_000_000;
/// Rows read by one statement of the comparison.
const ROWS_PER_CHECK: u32 = 1_000;

/// `visits` stands for a table the damage never touches.
pub const SCHEMA: &str = "CREATE TABLE people (id INTEGER PRIMARY KEY, amount INTEGER NOT NULL, body TEXT NOT NULL); \
     CREATE TABLE visits (id INTEGER PRIMARY KEY, person INTEGER NOT NULL);";

/// The statements that grow `people` from `from` rows to `size`. Each can be
/// sent again after a lost answer.
pub fn grow(from: u32, size: Size) -> Vec<String> {
    let step = (PER_STATEMENT / size.body).max(1);
    let mut out = Vec::new();
    let mut first = from + 1;
    while first <= size.rows {
        let last = (first + step - 1).min(size.rows);
        out.push(format!(
            "INSERT OR REPLACE INTO people (id, amount, body) \
             WITH RECURSIVE n(id) AS (SELECT {first} UNION ALL SELECT id + 1 FROM n WHERE id < {last}) \
             SELECT id, id * 7 % 1000 + 1, hex(randomblob({})) FROM n;",
            size.body / 2
        ));
        first = last + 1;
    }
    out
}

/// What a broken change does: a migration, wrong amounts and deleted rows.
/// The visit is a good row written meanwhile, which a restore loses.
pub const DAMAGE: &str = "ALTER TABLE people ADD COLUMN broken TEXT; \
     UPDATE people SET amount = 0 WHERE id <= 500; \
     DELETE FROM people WHERE id > 500 AND id <= 600; \
     INSERT INTO visits (person) VALUES (1);";

/// Statements that compare two databases: each table's columns, row counts,
/// sums of the numbers, and the length of the text. Changed characters of the
/// same length can go unseen.
pub fn check(rows: u32) -> String {
    let mut out = String::from(
        "SELECT name, type FROM pragma_table_info('people'); \
         SELECT count(*) AS n, sum(person) AS persons FROM visits;",
    );
    let mut from = 0;
    while from < rows {
        let to = from + ROWS_PER_CHECK;
        out.push_str(&format!(
            " SELECT count(*) AS n, sum(id) AS ids, sum(amount) AS amounts, \
             sum(length(body)) AS chars, sum(instr(body, 'ABCD')) AS marks \
             FROM people WHERE id > {from} AND id <= {to};"
        ));
        from = to;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn growing_covers_every_row_once() {
        let mut from = 0;
        for size in SIZES {
            let mut next = from + 1;
            for sql in grow(from, size) {
                assert!(sql.contains(&format!("SELECT {next} UNION ALL")), "{sql}");
                let last: u32 = sql
                    .split("id < ")
                    .nth(1)
                    .and_then(|s| s.split(')').next())
                    .and_then(|s| s.parse().ok())
                    .unwrap_or_default();
                assert!((last - next + 1) * size.body <= PER_STATEMENT);
                next = last + 1;
            }
            assert_eq!(next, size.rows + 1);
            from = size.rows;
        }
    }

    #[test]
    fn sizes_are_what_their_labels_say() {
        let (mut chars, mut from) = (0_u64, 0);
        for (size, mb) in SIZES.into_iter().zip([10, 100, 1_000]) {
            chars += u64::from(size.rows - from) * u64::from(size.body);
            from = size.rows;
            assert_eq!(chars / 1_000_000, mb, "{}", size.label);
        }
    }

    #[test]
    fn the_check_covers_the_last_row() {
        assert!(check(3_800).contains("id > 3000 AND id <= 4000"));
        assert_eq!(check(2_000).matches("FROM people").count(), 2);
    }
}
