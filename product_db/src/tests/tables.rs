//! Tables like a product declares them.

use crate::{Column, Index, Kind, Table};

pub static FEEDBACK: Table = Table {
    name: "feedback",
    columns: &[
        Column::new("id", Kind::Text),
        Column::new("topic", Kind::Text),
        Column::optional("rating", Kind::Integer),
        Column::optional("note", Kind::Text),
        Column::new("created_at", Kind::Integer),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "feedback_by_time",
        columns: &["created_at"],
    }],
};

pub static NOTES: Table = Table {
    name: "notes",
    columns: &[
        Column::new("id", Kind::Integer),
        Column::new("body", Kind::Text),
        Column::new("score", Kind::Real),
    ],
    key: &["id"],
    indexes: &[],
};

#[test]
fn test_migration_makes_the_tables_and_usage() {
    let sql = crate::migration(&[&FEEDBACK, &NOTES]).unwrap();
    assert!(sql.contains("CREATE TABLE IF NOT EXISTS feedback ("));
    assert!(sql.contains("PRIMARY KEY (id)"));
    assert!(sql.contains("CREATE INDEX IF NOT EXISTS feedback_by_time ON feedback (created_at);"));
    assert!(sql.contains("CREATE TABLE IF NOT EXISTS product_db_usage"));
    let db = super::sqlite::db();
    db.execute_batch(&sql).unwrap(); // safe to run twice
}

#[test]
fn test_bad_tables_are_refused() {
    static USAGE: Table = Table {
        name: "product_db_usage",
        columns: &[Column::new("a", Kind::Text)],
        key: &["a"],
        indexes: &[],
    };
    static NO_KEY: Table = Table {
        name: "t",
        columns: &[Column::new("a", Kind::Text)],
        key: &[],
        indexes: &[],
    };
    static TWICE: Table = Table {
        name: "t",
        columns: &[Column::new("a", Kind::Text), Column::new("a", Kind::Text)],
        key: &["a"],
        indexes: &[],
    };
    static MISSING_INDEX_COLUMN: Table = Table {
        name: "t",
        columns: &[Column::new("a", Kind::Text)],
        key: &["a"],
        indexes: &[Index {
            name: "t_b",
            columns: &["b"],
        }],
    };
    static BAD_NAME: Table = Table {
        name: "t; DROP TABLE x",
        columns: &[Column::new("a", Kind::Text)],
        key: &["a"],
        indexes: &[],
    };
    for table in [&USAGE, &NO_KEY, &TWICE, &MISSING_INDEX_COLUMN, &BAD_NAME] {
        assert!(crate::migration(&[table]).is_err(), "{}", table.name);
    }
}
