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
fn test_migration_keys_every_table_by_tenant_first() {
    let sql = crate::migration(&[&FEEDBACK, &NOTES]).unwrap();
    assert!(sql.contains("PRIMARY KEY (tenant, id)"));
    assert!(sql.contains("ON feedback (tenant, created_at)"));
    assert!(sql.contains("CREATE TABLE IF NOT EXISTS tenant_usage"));
    let db = super::sqlite::db();
    db.execute_batch(&sql).unwrap(); // safe to run twice
}

#[test]
fn test_bad_tables_are_refused() {
    static OWN_TENANT: Table = Table {
        name: "t",
        columns: &[Column::new("tenant", Kind::Text)],
        key: &["tenant"],
        indexes: &[],
    };
    static NO_KEY: Table = Table {
        name: "t",
        columns: &[Column::new("a", Kind::Text)],
        key: &[],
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
    for table in [&OWN_TENANT, &NO_KEY, &MISSING_INDEX_COLUMN, &BAD_NAME] {
        assert!(crate::migration(&[table]).is_err(), "{}", table.name);
    }
}

#[test]
fn test_tenants_must_be_plain_names() {
    for bad in ["", "Blue", "1x", "a-b", "a b", "a'", &"x".repeat(41)] {
        assert!(crate::Tenant::new(bad).is_err(), "{bad}");
    }
    assert!(crate::Tenant::new("blue_eel").is_ok());
}
