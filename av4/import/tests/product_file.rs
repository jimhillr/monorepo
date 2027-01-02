//! AVF-073: a product file, zipped or not, is read and imported. Every
//! file here is made up.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::io::Write;
use std::path::Path;

use av4_core::campaign::Campaign;
use av4_core::products::import::{Counts, Dash};
use av4_import::jet;
use av4_import::product_file::{Error, ProductFile, import_into, is_zip_name, open, read};
use common::jet_file::{self, JetTable, LONG, MONEY, TEXT, YES_NO};
use common::rows::{Cell, cents, text};
use common::{count, text as one_text};
use rusqlite::Connection;

/// The columns of a product file at layout 13.
const COLUMNS: [(&str, u8); 13] = [
    ("Products Campaign Year", LONG),
    ("Products Campaign Number", LONG),
    ("Products Catalog Number", TEXT),
    ("Products Page", TEXT),
    ("Products Description", TEXT),
    ("Products Shade Color Fragrance", TEXT),
    ("Products Size", TEXT),
    ("Products Tax1", YES_NO),
    ("Products Tax2", YES_NO),
    ("Products Quanity On Hand", LONG),
    ("Products Last Price", MONEY),
    ("Products Reg Price", MONEY),
    ("Products Earnings Flag", TEXT),
];

fn row(campaign: i32, catalog: &str, name: &str) -> Vec<Cell> {
    vec![
        Cell::Long(if campaign == 0 { 0 } else { 2007 }),
        Cell::Long(campaign),
        text(catalog),
        text("12"),
        text(name),
        text("Rose"),
        Cell::Null,
        Cell::YesNo(true),
        Cell::YesNo(false),
        Cell::Null,
        cents(999),
        cents(1299),
        text("R"),
    ]
}

/// A products table with two campaigns' products and a baseline one.
fn products() -> JetTable {
    let mut table = JetTable::new("Products", &COLUMNS);
    table.push(row(5, "123-456", "Invented cream"));
    table.push(row(6, "222222", "Invented soap"));
    table.push(row(0, "333333", "Left out"));
    table
}

/// Takes columns out of a table, as an older file lacks them.
fn without(mut table: JetTable, columns: &[&str]) -> JetTable {
    for name in columns {
        let at = table
            .columns
            .iter()
            .position(|(known, _)| known == name)
            .unwrap();
        table.columns.remove(at);
        for row in &mut table.rows {
            row.cells.remove(at);
        }
    }
    table
}

fn file(table: JetTable) -> Vec<u8> {
    jet_file::build(&[table])
}

fn plain(table: JetTable) -> ProductFile {
    read(Path::new("campaign.AV4PD"), file(table)).unwrap()
}

/// A ZIP of files, each deflated or stored as it is.
fn zip(members: &[(&str, &[u8])], deflate: bool, comment: &[u8]) -> Vec<u8> {
    let long = |number: usize| u32::try_from(number).unwrap().to_le_bytes();
    let short = |number: usize| u16::try_from(number).unwrap().to_le_bytes();
    let mut out = Vec::new();
    let mut list = Vec::new();
    for (name, bytes) in members {
        let packed = if deflate {
            let mut encoder =
                flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
            encoder.write_all(bytes).unwrap();
            encoder.finish().unwrap()
        } else {
            bytes.to_vec()
        };
        let mut sum = flate2::Crc::new();
        sum.update(bytes);
        // What the header and the list entry share: version, flags,
        // method, time, date, check, lengths, name length, extra length.
        let mut shared = Vec::new();
        shared.extend_from_slice(&[20, 0, 0, 0]);
        shared.extend_from_slice(&short(if deflate { 8 } else { 0 }));
        shared.extend_from_slice(&[0; 4]);
        shared.extend_from_slice(&sum.sum().to_le_bytes());
        shared.extend_from_slice(&long(packed.len()));
        shared.extend_from_slice(&long(bytes.len()));
        shared.extend_from_slice(&short(name.len()));
        shared.extend_from_slice(&[0; 2]);
        let start = out.len();
        out.extend_from_slice(b"PK\x03\x04");
        out.extend_from_slice(&shared);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&packed);
        list.extend_from_slice(b"PK\x01\x02\x14\x00");
        list.extend_from_slice(&shared);
        list.extend_from_slice(&[0; 10]);
        list.extend_from_slice(&long(start));
        list.extend_from_slice(name.as_bytes());
    }
    let list_start = out.len();
    out.extend_from_slice(&list);
    out.extend_from_slice(b"PK\x05\x06\x00\x00\x00\x00");
    out.extend_from_slice(&short(members.len()));
    out.extend_from_slice(&short(members.len()));
    out.extend_from_slice(&long(list.len()));
    out.extend_from_slice(&long(list_start));
    out.extend_from_slice(&short(comment.len()));
    out.extend_from_slice(comment);
    out
}

fn new_database() -> Connection {
    let mut db = Connection::open_in_memory().unwrap();
    av4_core::db::create(&mut db, 2007).unwrap();
    db
}

#[test]
fn avf_073_a_product_file_is_imported() {
    let read = plain(products());
    assert!(read.has_campaigns);
    assert!(!read.not_unzipped);
    let mut db = new_database();
    // A campaign typed for a file that has its own is not used.
    let typed = Some(Campaign {
        year: 2010,
        number: 1,
    });
    let counts = import_into(&mut db, &read, Dash::Keep, typed).unwrap();
    assert_eq!(
        counts,
        Counts {
            processed: 2,
            added: 2,
            updated: 0
        }
    );
    let cream = "SELECT COUNT(*) FROM products WHERE campaign_year = 2007
         AND campaign_number = 5 AND catalog_number = '123-456' AND page = '12'
         AND description = 'Invented cream' AND shade_color_fragrance = 'Rose' AND size = ''
         AND tax1 <> 0 AND tax2 = 0 AND quantity_on_hand = 0 AND last_price = 99900
         AND reg_price = 129900 AND earnings_flag = 'R'";
    assert_eq!(count(&db, cream), 1);
    let soap = "SELECT COUNT(*) FROM products WHERE campaign_number = 6
         AND catalog_number = '222-222'";
    assert_eq!(count(&db, soap), 1);
    let left_out = "SELECT COUNT(*) FROM products WHERE description = 'Left out'";
    assert_eq!(count(&db, left_out), 0);
}

#[test]
fn avf_073_a_zipped_product_file_is_imported() {
    let inside = file(products());
    for (deflate, comment) in [(true, &b""[..]), (false, b"made up, PK\x05\x06 and all")] {
        let zipped = zip(&[("campaign.AV4PD", &inside)], deflate, comment);
        let read = read(Path::new("campaign.Zip"), zipped).unwrap();
        assert_eq!(read, plain(products()));
    }
    assert!(is_zip_name(Path::new("a.zip")));
    assert!(!is_zip_name(Path::new("zip.AV4PD")));
}

#[test]
fn avf_073_a_zip_with_more_than_one_file_is_refused() {
    let inside = file(products());
    let zipped = zip(&[("a.AV4PD", &inside), ("b.AV4PD", &inside)], true, b"");
    let refused = read(Path::new("two.zip"), zipped).unwrap_err();
    assert!(matches!(refused, Error::MoreThanOneFile));
    assert_eq!(
        refused.to_string(),
        "This file contains more than 1 zipped file.  Action Cancelled."
    );
}

#[test]
fn avf_073_a_zip_that_cannot_be_unpacked_is_read_as_it_is() {
    let inside = file(products());
    // A database someone named as a ZIP still comes in.
    let named = read(Path::new("campaign.zip"), inside.clone()).unwrap();
    assert!(named.not_unzipped);
    assert_eq!(named.products, plain(products()).products);
    // A damaged or cut ZIP is not a database.
    let whole = zip(&[("campaign.AV4PD", &inside)], true, b"");
    let mut damaged = whole.clone();
    damaged[200] ^= 0xFF;
    let mut with_password = whole.clone();
    let list = whole.len() - 22 - 46 - "campaign.AV4PD".len();
    with_password[list + 8] |= 1;
    let empty = zip(&[], true, b"");
    for bytes in [
        damaged,
        with_password,
        empty,
        whole[..90].to_vec(),
        Vec::new(),
    ] {
        let refused = read(Path::new("campaign.zip"), bytes).unwrap_err();
        assert!(matches!(refused, Error::NotADatabase));
        assert_eq!(refused.to_string(), "This is not a valid database.");
    }
}

#[test]
fn avf_073_a_file_from_before_campaigns_goes_into_the_one_typed() {
    let older = without(
        products(),
        &[
            "Products Campaign Year",
            "Products Campaign Number",
            "Products Reg Price",
        ],
    );
    let read = plain(older);
    assert!(!read.has_campaigns);
    assert!(read.products.iter().all(|row| row.reg_price.is_none()));
    let mut db = new_database();
    let refused = import_into(&mut db, &read, Dash::Remove, None).unwrap_err();
    assert!(matches!(refused, Error::NeedsCampaign));
    assert_eq!(count(&db, "SELECT COUNT(*) FROM products"), 0);

    let typed = av4_core::products::import::assigned_campaign(2007, 9).unwrap();
    let counts = import_into(&mut db, &read, Dash::Remove, Some(typed)).unwrap();
    assert_eq!(counts.added, 3);
    let there = "SELECT COUNT(*) FROM products WHERE campaign_year = 2007
         AND campaign_number = 9 AND catalog_number = '123456' AND reg_price = 0";
    assert_eq!(count(&db, there), 1);
}

#[test]
fn avf_073_notes_and_special_prices_come_along_when_the_file_has_them() {
    let mut newer = products();
    newer.columns.push(("Products Notes".to_owned(), TEXT));
    newer
        .columns
        .push(("Products Special Price".to_owned(), MONEY));
    for row in &mut newer.rows {
        row.cells.push(text("Smells nice"));
        row.cells.push(cents(500));
    }
    let kept = "SELECT notes || special_price FROM products
         WHERE campaign_number = 5 AND catalog_number = '123-456'";
    let mut db = new_database();
    import_into(&mut db, &plain(newer), Dash::Keep, None).unwrap();
    assert_eq!(one_text(&db, kept), "Smells nice50000");
    // A file without the columns leaves them as they were.
    let counts = import_into(&mut db, &plain(products()), Dash::Keep, None).unwrap();
    assert_eq!(counts.updated, 2);
    assert_eq!(one_text(&db, kept), "Smells nice50000");
}

#[test]
fn avf_073_what_is_not_a_product_file_is_refused_in_the_originals_words() {
    let name = Path::new("campaign.AV4PD");
    let refused = |bytes: Vec<u8>| read(name, bytes).unwrap_err();
    let error = refused(b"hello".to_vec());
    assert_eq!(error.to_string(), "This is not a valid database.");
    let error = refused(file(JetTable::new("Something", &[("Else", TEXT)])));
    assert_eq!(error.to_string(), "The Products table is missing.");
    for missing in ["Products Catalog Number", "Products Campaign Number"] {
        let error = refused(file(without(products(), &[missing])));
        assert_eq!(
            error.to_string(),
            "Can Not import from an Old Version of an AV4 database."
        );
    }
    let error = open(Path::new("/nowhere/at/all.AV4PD")).unwrap_err();
    assert_eq!(error.to_string(), "Database not Found.");

    let mut older_format = file(products());
    older_format[0x14] = 0;
    assert!(matches!(
        refused(older_format),
        Error::File(jet::Error::OlderFormat)
    ));

    // A campaign that cannot be one.
    let mut wrong = products();
    wrong.rows[0].cells[1] = Cell::Long(-5);
    let error = refused(file(wrong));
    assert!(matches!(error, Error::Column { column } if column == "Products Campaign Number"));
}

#[test]
fn avf_073_a_row_with_no_catalog_number_is_left_out() {
    let mut table = products();
    table.rows[0].cells[2] = Cell::Null;
    assert_eq!(plain(table).products.len(), 2);
}
