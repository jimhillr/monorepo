# Importing a database from the original

`av4_import` brings a customer's `.AV4DB` file into the new SQLite
database (AVF-007). This page says what it does, step by step, and where
it differs from the original's own upgrade on purpose. Why it reads the
file itself is in
[decision 0002](../decisions/0002-read-the-original-database-in-rust.md).

## What it accepts

| The file | What happens |
| --- | --- |
| Layout 2 to 18 (5.8.30 wrote 13, 5.12.8 writes 18) | Imported |
| A layout after 18 | Refused, in the original's words: "Your current database was created with a later version of AV4." |
| Layout 0 or 1, or no layout number | Refused, with advice to open it once in the old AV4 ([to-do](../../issues/import-databases-older-than-layout-2.md)) |
| The older Jet 3 file format | Refused |
| Damaged, cut short, or not a database | Refused |

A refused or failed import leaves the new database empty. The old file is
only ever read.

## What it does

The original brought an older database up to date when it opened it
(`Gs_Upgrade_DB` in `Av4_Load.bas`). The import does the same steps, in
the same order, in memory, then writes the result. The steps after
layout 13 were read from the 5.12.8 program
([layout 18](layout-18.md#what-the-upgrade-to-18-does)).

1. **Read** the layout number and the sixteen tables the port keeps.
   Report scratch tables and the Palm sync tables are not read.
2. **Clean up** (`Gs_Repair_Nulls`): empty text becomes `''`, empty
   numbers 0, every money and percent value is rounded to two decimals
   (a tie to the even cent), and product rows with no catalog number, or
   with no description, shade, size and page, are removed.
3. **Give each table the columns of layout 18.** A column the old table
   did not have starts empty. Rows are copied in the order they are in the
   file. For layouts before 13, a second order row with the same key as an
   earlier one is left out, and order rows are numbered from 1. A second
   product with the same campaign and catalog number as an earlier one is
   left out the same way. A customers table that still has the early
   "Delivery Date Time" column keeps its dates as the delivery date.
4. **Apply each layout's changes** the database has not had:

   | Layout | Change |
   | --- | --- |
   | 3 | Last campaign of the year is 30 where empty, with a reminder to set it in Options |
   | 4 | Order print choices move into Options; email subject and body get their starting text; orders get entered and changed dates of January 1 of their campaign year (a year of one or two digits is read as Windows reads it, 0 to 29 as 2000 to 2029 and 30 to 99 as 1930 to 1999); products are not marked for a baseline update |
   | 5 | "Use baseline price" is off where empty |
   | 6 | Customers get the second label flag on and empty countries; an order line's regular price is its unit price; baseline products get a regular price (see the question below) |
   | 7 | Delivery messages and "show delivery info" start empty and off |
   | 8 | "Show savings" is off; savings messages are empty |
   | 9 | Paper type is `U`; every customer gets a helper percent for every earnings type, from the one percent they had |
   | 10 | Helper invoice detail is on for business helpers, off for others |
   | 11 | "Use discounted total" is off |
   | 12 | The discount applied to each order line is 0 |
   | 13 | Customers are marked delivered; payments move out of the orders table (below); an order is delivered where its payment mark was 1 and not where it was 0; the baseline price update choice is off |
   | 14 | An order row still without a delivered mark is delivered, and the person is told. That is every order of a layout 13 file |
   | 15 | An order is marked as on the order summary, on all its rows, when any of its item rows was |
   | 16 | Stock on hand moves from each product into an inventory row; products get empty notes and a special price of 0; order rows with a special price of 0 get empty notes |
   | 17 | Customers get gender `F` and language `English` |
   | 18 | Customers get the picture `NO Picture`; the back order message is copied into the original back order message; Options get the nine points titles and an empty state, zip and country |

5. **Move payments** (before layout 13, `Convert_Payments2`): each
   `PAYMENT` row of an order becomes a row of Payments, numbered within
   the customer's campaign, marked deposited if it was banked. Then the
   `PAYMENT`, `PAYMENTNET`, `BALANCE` and `BALANCENET` rows are removed
   from Orders.
6. **Clean up again**, then **update baseline products**
   (`Update_Product_Baseline`): each campaign product marked for it sets
   the price of its baseline product (making one if there is none), and
   everything on hand moves to the baseline.
7. **Write** the tables into a new SQLite database made by `av4_core`,
   replacing its starting options, earnings types, campaign totals and
   invoice words with the file's own. A file with no invoice words
   (before layout 17) keeps the new database's, which are 5.12.8's.
8. **Check** that every order's grand total and every customer's balance
   are the same as in the file. If any differs, nothing is kept.

Saved order rows are copied as they are. Nothing works an order out
again: orders saved by older releases followed older rules
([order math](order-math.md)), and the saved totals are what the customer
was charged.

## What the original asked

- **"Do you wish to update all baseline prices to zero?"** (before layout
  6). The import takes the answer from its caller; the original's default
  was No, which keeps the price on file.
- **Order print choices** (before layout 4) came from a settings file
  beside the program. The import cannot see that file, so its caller
  passes them; they default to the original's own defaults.
- **"Upgrade now?" and the backup.** The import never changes the old
  file, so there is nothing to back up. The screen that offers the import
  asks before it starts
  ([the main window](main-window.md#opening-a-database-of-the-original)).

## Where it differs, on purpose

| The original | The import | Why |
| --- | --- | --- |
| Changed the file in place, after a backup | Reads the file and writes a new database | The old file stays as it was, so the old AV4 still opens it |
| Kept card details | Counts the customers who have them, leaves them out, and tells the person | They may only be stored encrypted (AVF-009), and that storage is [not built yet](../../issues/card-details-encrypted.md) |
| Numbered a payment by counting on from the row before, which can give one number twice when a customer's payment rows are apart in the file; the second such payment then failed to save | Gives that payment the next free number, and counts it in the report | No payment is lost. None of the databases in the archives has this case |
| Stopped part-way on an error, leaving a half-upgraded file | All or nothing | A failed import leaves an empty database and an untouched file |
| Upgraded layouts 0 and 1 too | Refuses them | Those databases have another payment shape again; [to-do](../../issues/import-databases-older-than-layout-2.md) |
| Dates held a time to a fraction of a second | Dates are kept to the second | The new database keeps dates as text |

## What the person is told

`Report` holds counts only, never a value from a row: the layout, rows
read and written per table, order rows left out, payments renumbered,
values rounded, how many orders and customers were checked, and notes to
show. The notes are the original's own messages, plus the one about card
details.

## How it was checked

Tests use made-up databases, built in the old file format at every layout
from 2 to 18 by a small writer in `import/tests/common`.

The databases in the original's archives hold real customers. They were
read where they are, by a throwaway program, and only counts came back:

- The reader was compared with mdbtools on every table of the 373 Jet 4
  files. Every table had the same rows. The differences were in how the
  two print things: mdbtools drops the seconds of a time where the reader
  rounds, and lists moved rows at their new place where the reader keeps
  them where Jet does.
- Every one of the 307 files at layouts 2 to 5 imports, and all 100,544
  order totals and 18,042 customer balances in them match. None has a
  duplicate order row or a payment that needed another number.
- The other 117 files are refused: 35 are Jet 3, 41 state no layout or
  layout 0, 24 are the developer's own test files numbered 97 to 99, 16
  are not databases, and 1 is damaged (mdbtools cannot read all of it
  either).
- The archives hold no database at layouts 6 to 18, so those steps are
  checked against the source, or the 5.12.8 program, and with made-up
  databases only. A file that 5.12.8 itself saved is
  [still to be tried](../../issues/check-the-port-against-a-5-12-8-database.md).
