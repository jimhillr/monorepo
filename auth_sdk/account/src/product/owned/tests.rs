//! The handler over `SQLite`, the engine D1 runs.
#![allow(clippy::unwrap_used)]
#![allow(clippy::unused_async_trait_impl)] // `SQLite` answers at once.

use std::cell::RefCell;

use futures_executor::block_on;
use product_db::{Column, Index, Kind, Statement, Value, WriteBatch, migration};
use rusqlite::types::Value as Sql;
use rusqlite::{Connection, params_from_iter};

use super::*;
use crate::product::apply;
use crate::wire::{Current, Standing};

static NOTES: Table = Table {
    name: "notes",
    columns: &[
        Column::new("id", Kind::Text),
        Column::owner("sub", Kind::Text),
        Column::new("text", Kind::Text),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "notes_by_sub",
        columns: &["sub"],
    }],
};

struct Sqlite(RefCell<Connection>);

fn params(statement: &Statement) -> Vec<Sql> {
    let sql = |v: &Value| match v {
        Value::Text(t) => Sql::Text(t.clone()),
        Value::Int(n) => Sql::Integer(*n),
        Value::Real(n) => Sql::Real(*n),
        Value::Null => Sql::Null,
    };
    statement.values().iter().map(sql).collect()
}

impl Store for Sqlite {
    async fn all<T: DeserializeOwned>(&self, query: &Select) -> Result<Vec<T>, Error> {
        let statement = Statement::select(query)?;
        let db = self.0.borrow();
        let mut prepared = db.prepare(statement.sql()).unwrap();
        let names: Vec<String> = prepared.column_names().map(Into::into).collect();
        let rows = prepared
            .query_map(params_from_iter(params(&statement)), |row| {
                let cell = |(i, name): (usize, &String)| {
                    let value = match row.get::<_, Sql>(i).unwrap() {
                        Sql::Text(t) => t.into(),
                        Sql::Integer(n) => n.into(),
                        _ => serde_json::Value::Null,
                    };
                    (name.clone(), value)
                };
                Ok(names.iter().enumerate().map(cell).collect())
            })
            .unwrap()
            .map(|row| serde_json::from_value(serde_json::Value::Object(row.unwrap())).unwrap())
            .collect();
        Ok(rows)
    }

    async fn write(&self, writes: &[Write]) -> Result<(), Error> {
        let batch = WriteBatch::new(0, 1_000, writes)?;
        let mut db = self.0.borrow_mut();
        let tx = db.transaction().unwrap();
        for s in &batch.statements {
            tx.execute(s.sql(), params_from_iter(params(s))).unwrap();
        }
        tx.commit().unwrap();
        Ok(())
    }
}

fn store() -> Sqlite {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(&migration(&[&NOTES]).unwrap()).unwrap();
    db.execute_batch(
        "INSERT INTO notes (id, sub, text) VALUES ('1', 'ada', 'hers'), ('2', 'bob', 'his')",
    )
    .unwrap();
    Sqlite(RefCell::new(db))
}

impl Sqlite {
    /// The notes the product still shows, and the ones it still keeps.
    fn notes(&self) -> (Vec<String>, i64) {
        #[derive(Deserialize)]
        struct Note {
            text: String,
        }
        let shown: Vec<Note> = block_on(self.all(&Select::all(&NOTES).columns(&["text"]))).unwrap();
        let kept = "SELECT count(*) FROM notes";
        let kept = self.0.borrow().query_row(kept, [], |r| r.get(0)).unwrap();
        (shown.into_iter().map(|n| n.text).collect(), kept)
    }
}

fn step(store: &Sqlite, record_id: &str, rev: u64, standing: Standing) -> bool {
    let handler = OwnedTables {
        store,
        tables: &[&NOTES],
        record_id,
        now_ms: rev,
    };
    let applied = block_on(apply(&handler, "ada", Current { rev, standing })).unwrap();
    assert_eq!(applied.rev, rev);
    block_on(handler.closed("ada")).unwrap()
}

const CLOSED: Standing = Standing::Closed { erase_at: 9 };

#[test]
fn closing_hides_only_their_rows_and_opening_brings_them_back() {
    let store = store();
    assert!(step(&store, "r1", 1, CLOSED));
    assert_eq!(store.notes(), (vec!["his".into()], 2));
    // The account service may say it twice.
    assert!(step(&store, "r2", 1, CLOSED));
    assert!(!step(&store, "r3", 2, Standing::Open));
    assert_eq!(store.notes().0.len(), 2);
}

#[test]
fn erasing_deletes_their_rows_and_keeps_a_record_without_the_id() {
    for close_first in [true, false] {
        let store = store();
        if close_first {
            step(&store, "r1", 1, CLOSED);
        }
        // Erased, so nothing is waiting: the same ID could start afresh.
        assert!(!step(&store, "r2", 2, Standing::Erase));
        assert!(!step(&store, "r3", 2, Standing::Erase));
        assert_eq!(store.notes(), (vec!["his".into()], 1));
        let named = "SELECT count(*) FROM product_db_deletions WHERE owner IS NOT NULL";
        let named: i64 = store.0.borrow().query_row(named, [], |r| r.get(0)).unwrap();
        assert_eq!(named, 0);
    }
}
