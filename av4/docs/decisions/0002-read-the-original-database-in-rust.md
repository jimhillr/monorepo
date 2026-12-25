# 0002. Read the original's database with our own small reader

- Status: Proposed
- Date: 2026-12-24

## Context

Customers must be able to open their old `.AV4DB` file in the new AV4
(AVF-007). That file is a Microsoft Jet 4 database, the format of Access
2000. Decision [0001](0001-port-av4-to-rust.md) left open how to read it:
"Reading Jet files from Rust has no well-kept library. The importer may
have to ask customers to export, or ship a small converter."

Two things are fixed. The person using AV4 should have nothing extra to
install, and the repository is Rust only.

What an AV4 database needs from a reader is small: the list of tables,
each table's columns, and its rows. It has no need of indexes, queries,
forms, relationships or writing.

The options:

| Option | Nothing extra to install | Rust only | New dependencies | Notes |
| --- | --- | --- | --- | --- |
| Our own read-only reader in `av4_import` | Yes | Yes | None | About 750 lines. We keep it. |
| The `jetdb` crate (0.4, MIT or Apache-2.0) | Yes | Yes | 13 direct, among them old ciphers and hashes for protected files | One author, under a year old. Each new crate needs a license entry, and the ciphers need entries in the cryptography inventory. |
| mdbtools, shipped beside the app | Yes, if bundled | No (C) | A C program per operating system | Good as a second opinion while building, not as a part to ship. |
| Ask customers to export from Access or the old AV4 | No | Yes | None | Most customers do not have Access, and the old AV4 has no export of everything. |
| The Access database engine through ODBC | No | Yes | A Microsoft installer, Windows only | Fails the first rule. |

## Decision

1. **`av4_import` reads Jet 4 files itself**, in the `jet` module: the
   file header, the catalog of tables, table definitions and data pages,
   with text, numbers, dates, money and long text. Every read is bounds
   checked, so a damaged file is an error and never a crash. The crate
   forbids unsafe code like the rest of the workspace.
2. **It only reads.** The customer's file is opened for reading, taken
   into memory and never written.
3. **It reads what AV4 wrote and nothing more.** A file in the older Jet 3
   format, or one the reader cannot make sense of, is refused with a
   message. The reader has no code for protected or encoded files; such a
   file is refused as unreadable.
4. **mdbtools is the second opinion, on a developer's machine only.** The
   reader was compared with it table by table on the databases in the
   original's archives, read where they are (see
   [the import page](../legacy/import.md#how-it-was-checked)). mdbtools is
   not a dependency and is not shipped.
5. **Tests make their own Jet files.** A small writer under
   `import/tests/common` builds made-up databases in the old layouts, with
   the shapes real files have. No real database is in the repository.

## Cost at scale

No running cost at any size: the import runs once per customer, on their
computer, in a second or two for a database of tens of megabytes.

| | Now | 5x | 100x |
| --- | --- | --- | --- |
| Running cost per month | $0 | $0 | $0 |

The cost is upkeep of about 750 lines that read a format that will not
change again.

## Downsides

- **We own a file-format reader.** A shape of file we have not met could
  be read wrong. The guard is that every import compares order totals and
  customer balances with the original and keeps nothing when they differ,
  and that the reader agreed with mdbtools on every AV4 table of every
  readable database in the archives.
- **Jet 3 files are refused.** The oldest AV4 databases are in that
  format and have no layout number. Their owners must open them once in
  their old AV4 first
  ([to-do](../../issues/import-databases-older-than-layout-2.md)).
- **A file from another Access version** (2007 and later use a different
  format) is refused. AV4 never wrote one.
- **If a well-kept Jet crate appears**, switching to it means replacing
  one module behind `jet::Database`.
