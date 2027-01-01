//! Everything Cued keeps, in its own D1 database.
//!
//! [`OWNED`] tables are about a person, who is an account ID and never an
//! email. The others hold public facts about titles and nothing about who
//! asked for them. A title's facts are one row of JSON: a row per episode
//! would spend hundreds of the day's row budget on one long show, and the
//! rules always read a show whole.

use product_db::{Column, Index, Kind, Table};

/// The titles on a person's watchlist. One they have finished stays here
/// and is left out when the list is read, so undoing a tick brings it back.
pub static LIST_ITEMS: Table = Table {
    name: "list_items",
    columns: &[
        Column::owner("account_id", Kind::Text),
        // `show-2913` or `film-2430466`.
        Column::new("title", Kind::Text),
        Column::new("added_at_ms", Kind::Integer),
    ],
    key: &["account_id", "title"],
    indexes: &[],
};

/// One row per film or episode a person watched.
pub static WATCHED: Table = Table {
    name: "watched",
    columns: &[
        Column::owner("account_id", Kind::Text),
        // `film-2430466` or `episode-208385`.
        Column::new("item", Kind::Text),
        // The film again, or the episode's show.
        Column::new("title", Kind::Text),
        // An episode's season, so a season is cleared in one statement.
        Column::optional("season", Kind::Integer),
        // The person's own day, `yyyy-mm-dd`.
        Column::new("on_day", Kind::Text),
        Column::new("at_ms", Kind::Integer),
        // 1 when the title was together-only and they went ahead.
        Column::optional("went_ahead", Kind::Integer),
    ],
    key: &["account_id", "item"],
    indexes: &[],
};

/// Who shares with whom: a row for each of the two. The key allows a person
/// one partner, however many links are accepted at the same moment.
pub static PARTNERS: Table = Table {
    name: "partners",
    columns: &[
        Column::owner("account_id", Kind::Text),
        Column::new("partner_id", Kind::Text),
        // The day it began, in UTC.
        Column::new("since", Kind::Text),
    ],
    key: &["account_id"],
    indexes: &[],
};

/// The one open invite link a person may have. The link's secret is kept
/// only as its SHA-256, and the row goes when the link is used, canceled or
/// out of time.
pub static INVITES: Table = Table {
    name: "invites",
    columns: &[
        Column::owner("account_id", Kind::Text),
        Column::new("secret_hash", Kind::Text),
        Column::new("ends_at_ms", Kind::Integer),
    ],
    key: &["account_id"],
    indexes: &[
        Index {
            name: "invites_by_secret",
            columns: &["secret_hash"],
        },
        Index {
            name: "invites_by_end",
            columns: &["ends_at_ms"],
        },
    ],
};

/// The last suggestion of each title from a person to their partner.
pub static SUGGESTIONS: Table = Table {
    name: "suggestions",
    columns: &[
        // Who suggests it.
        Column::owner("account_id", Kind::Text),
        Column::new("title", Kind::Text),
        Column::new("partner_id", Kind::Text),
        // `cued_core::suggestion::State`.
        Column::new("state", Kind::Text),
        Column::new("at_ms", Kind::Integer),
    ],
    key: &["account_id", "title"],
    indexes: &[],
};

/// Titles two partners marked together-only: a row for each of the two.
pub static TOGETHER_ONLY: Table = Table {
    name: "together_only",
    columns: &[
        Column::owner("account_id", Kind::Text),
        Column::new("title", Kind::Text),
        Column::new("partner_id", Kind::Text),
    ],
    key: &["account_id", "title"],
    indexes: &[],
};

/// How often a person did something limited, on the last day they did.
pub static DAILY_USES: Table = Table {
    name: "daily_uses",
    columns: &[
        Column::owner("account_id", Kind::Text),
        Column::new("what", Kind::Text),
        // Days since 1970, in UTC.
        Column::new("day", Kind::Integer),
        Column::new("uses", Kind::Integer),
    ],
    key: &["account_id", "what"],
    indexes: &[],
};

/// Which version of the agreement a person agreed to, and when.
pub static PEOPLE: Table = Table {
    name: "people",
    columns: &[
        Column::owner("account_id", Kind::Text),
        Column::new("agreed_version", Kind::Integer),
        Column::new("agreed_at_ms", Kind::Integer),
    ],
    key: &["account_id"],
    indexes: &[],
};

/// Every table about a person.
pub static OWNED: [&Table; 8] = [
    &PEOPLE,
    &LIST_ITEMS,
    &WATCHED,
    &PARTNERS,
    &INVITES,
    &SUGGESTIONS,
    &TOGETHER_ONLY,
    &DAILY_USES,
];

pub static SHOWS: Table = Table {
    name: "shows",
    columns: &[
        // `ShowId`, which holds the source and its own number.
        Column::new("id", Kind::Integer),
        // `StoredShow` as JSON.
        Column::new("facts", Kind::Text),
        Column::new("read_at_ms", Kind::Integer),
        Column::new("due_at_ms", Kind::Integer),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "shows_by_due",
        columns: &["due_at_ms"],
    }],
};

pub static FILMS: Table = Table {
    name: "films",
    columns: &[
        Column::new("id", Kind::Integer),
        // `StoredFilm` as JSON.
        Column::new("facts", Kind::Text),
        Column::new("read_at_ms", Kind::Integer),
        Column::new("due_at_ms", Kind::Integer),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "films_by_due",
        columns: &["due_at_ms"],
    }],
};

pub static FILM_SERIES: Table = Table {
    name: "film_series",
    columns: &[
        Column::new("id", Kind::Integer),
        // `FilmSeries` as JSON.
        Column::new("facts", Kind::Text),
        Column::new("read_at_ms", Kind::Integer),
        Column::new("due_at_ms", Kind::Integer),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "film_series_by_due",
        columns: &["due_at_ms"],
    }],
};

/// What the sources answered to a search lately, by its words alone.
pub static SEARCHES: Table = Table {
    name: "searches",
    columns: &[
        Column::new("words", Kind::Text),
        Column::new("found", Kind::Text),
        Column::new("at_ms", Kind::Integer),
    ],
    key: &["words"],
    indexes: &[Index {
        name: "searches_by_time",
        columns: &["at_ms"],
    }],
};

/// The queue for each title source (`app::queue`): when each request may be
/// sent, and never whose it was.
pub static TURNS: Table = Table {
    name: "turns",
    columns: &[
        Column::new("source", Kind::Text),
        Column::new("n", Kind::Integer),
        Column::new("at_ms", Kind::Integer),
    ],
    key: &["source", "n"],
    indexes: &[],
};

/// One row: until when a source asked to be left alone
/// (`cued_catalog::Paces`).
pub static PACES: Table = Table {
    name: "paces",
    columns: &[
        Column::new("id", Kind::Integer),
        Column::new("paces", Kind::Text),
    ],
    key: &["id"],
    indexes: &[],
};

/// Every table, in the order the migration makes them.
pub static ALL: [&Table; 14] = [
    &PEOPLE,
    &LIST_ITEMS,
    &WATCHED,
    &PARTNERS,
    &INVITES,
    &SUGGESTIONS,
    &TOGETHER_ONLY,
    &DAILY_USES,
    &SHOWS,
    &FILMS,
    &FILM_SERIES,
    &SEARCHES,
    &TURNS,
    &PACES,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_migration_is_these_tables() -> Result<(), product_db::Error> {
        let committed = include_str!("../migrations/0001_cued.sql");
        assert_eq!(committed, product_db::migration(&ALL)?);
        Ok(())
    }

    #[test]
    fn every_table_about_a_person_is_deleted_with_them() {
        for table in ALL {
            let owned = OWNED.iter().any(|owned| owned.name == table.name);
            assert_eq!(table.owner().is_some(), owned, "{}", table.name);
        }
    }
}
