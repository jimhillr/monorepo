# The 5.12.8 database: layout 18

Release 5.12.8 (January 2013) is the program customers run. Its database
is **layout 18**. The v5.8.30 source stops at layout 13
([the database](database.md)), and there is no source for anything later
([the release after the source](newer-release.md)).

This page is every table and field 5.12.8 has that layout 13 does not.
The port's database is this layout:
[`core/src/db/layout_18.sql`](../../core/src/db/layout_18.sql) adds it on
top of [`schema.sql`](../../core/src/db/schema.sql).

## How it was read

No database made by 5.12.8 was among the files handed over, and the
program was not run. Everything here comes from the program file itself
(`AV4.exe` 5.12.0.8 in the demo installer):

- **Tables and fields.** The program makes each table one field at a
  time, as the 5.8.30 source does in `Av4_Load.bas`, and each step names
  the field, its type and its length. Reading those steps for the fields
  5.8.30 also has gives back the 5.8.30 source's own list exactly, so
  the same reading is trusted for the new ones.
- **The layout number.** The program compares a database's number with
  18 before it offers to upgrade.
- **The upgrade steps.** Each is behind a comparison of that number with
  the layout the step belongs to. The same reading gives back the
  5.8.30 source's own numbers for the steps up to 13.
- **Starting values.** From the statements the upgrade runs
  (`Gs_Set_Defaults_...`), and from what the program gives a new customer
  and a new options row.

What this cannot show is anything the program does without naming it in
text. Those gaps are listed [at the end](#not-known-yet).

## Tables added

None of the three has a key or an index.

### `Inventory`

Stock the representative keeps at home. One catalog number can have many
rows: the stock on hand, and a row for each sale from it.

| Field | Type | Length |
| --- | --- | --- |
| `Inventory Catalog Number` | Text | 10 |
| `Inventory Description` | Text | 255 |
| `Inventory Shade Color Fragrance` | Text | 255 |
| `Inventory Size` | Text | 255 |
| `Inventory Notes` | Text | 255 |
| `Inventory Category` | Text | 255 |
| `Inventory Price` | Currency | |
| `Inventory Qty` | Long | |
| `Inventory Storage Location` | Text | 255 |
| `Inventory Sold To Name` | Text | 255 |
| `Inventory Sold To Qty` | Long | |
| `Inventory Sold To Campaign Year` | Integer | |
| `Inventory Sold to Campaign Number` | Integer | |
| `Inventory Delete Flag` | Integer | |

### `Translations`

The invoice's words in another language:
[the words themselves](translations.md).

| Field | Type | Length |
| --- | --- | --- |
| `Translations Language` | Text | 255 |
| `Translations Key` | Integer | |
| `Translations Description` | Text | 255 |
| `Translations Female` | Text | 255 |
| `Translations Male` | Text | 255 |

### `ExeHistory`

Which version of the program opened the database, and when. The fields
have no table prefix.

| Field | Type | Length |
| --- | --- | --- |
| `RunDate` | Date | |
| `ExeVersion` | Text | 255 |
| `DbVersion` | Text | 255 |
| `Comments` | Text | 255 |

## Fields added to layout 13's tables

| Table | Field | Type | Length | Comes after | Starts as |
| --- | --- | --- | --- | --- | --- |
| `Customers` | `Customers Gender` | Text | 1 | `Customers Delivered` | `F` |
| `Customers` | `Customers Language` | Text | 255 | | `English` |
| `Customers` | `Customers Picture URL` | Text | 255 | | `No Picture` for a new customer; the upgrade writes `NO Picture` |
| `Orders` | `Orders Notes` | Text | 255 | `Orders Size` | empty |
| `Orders` | `Orders Special Price` | Currency | | `Orders Reg Price` | 0 |
| `Orders` | `Orders BO Message Original` | Text | 50 | `Orders BO Message` | The upgrade copies `Orders BO Message` into it |
| `Orders` | `Orders Delivered` | Text | 1 | `Orders Savings Message` | `Y` or `N`; see [the upgrade](#what-the-upgrade-to-18-does) |
| `Products` | `Products Notes` | Text | 255 | `Products Size` | empty |
| `Products` | `Products Special Price` | Currency | | `Products Reg Price` | 0 |
| `Options` | `Options Rep State` | Text | 50 | `Options Rep CSZ` | empty |
| `Options` | `Options Rep Zip` | Text | 10 | | empty |
| `Options` | `Options Rep Country` | Text | 2 | | empty |
| `Options` | `Options Points Title1` to `Title9` | Text | 20 | `Options Substitution Message` | `Points 1` to `Points 9` |
| `Options` | `Options Baseline Price Update Flag` | Text | 1 | `Options Override Product Price` | `N` |
| `Payments` | `Payments Grid Usage` | Text | 255 | `Payments Check Number` | empty |

`Payments Grid Usage` is scratch space: the Utilities payment grids
write the customer's name into a working copy of it to sort by, and the
real table's is set back to empty. The port leaves it out, as it leaves
out the old program's work tables.

## Fields that grew

Six text fields went from 30 characters to 255. The program still has a
setting named `LimitTo30` and the message "Products are limited to 30
characters.", so the old limit can be kept.

| Table | Field |
| --- | --- |
| `Orders` | `Orders Product`, `Orders Shade`, `Orders Size` |
| `Products` | `Products Description`, `Products Shade Color Fragrance`, `Products Size` |

Nothing in layout 13 was removed. `Payments` has no `Payments Delivered`
or `Payments Banked` field in either release: the lines that would make
them are switched off in the 5.8.30 source, and 5.12.8 does not make them
either. The marks live on the order's rows (`Orders Payment Delivered`,
`Orders Payment Banked`) and, from layout 18, in `Orders Delivered`.

## What the upgrade to 18 does

5.12.8 upgrades an older database the way 5.8.30 does: it asks, backs
the file up, cleans up empty values, rebuilds each table, then runs the
steps the file has not had. Each step is under a test of the file's
layout number, so the program itself says which layout brought which
change. The port's [import](import.md) does the same steps.

| A file before layout | Gets |
| --- | --- |
| 13 | `Orders Delivered` becomes `Y` where `Orders Payment Delivered` is 1 and `N` where it is 0. Options get baseline price update `N` |
| 14 | Any order row still without `Y` or `N` becomes `Y`, and if there were any the program says "Due to upgrade requirements some or all delivery flags have been set to DELIVERED." |
| 15 | `Orders Summary Printed` becomes the same on every row of an order: on when any of its item rows had it on |
| 16 | Stock moves from Products to Inventory: every product with `Products Quanity On Hand` above 0 gets an `Inventory` row (catalog number, description, shade, size, last price as the price, quantity on hand as the quantity), then every product's quantity on hand is set to 0. Products get empty notes and a special price of 0. Order rows with a special price of 0 get empty notes |
| 17 | Customers get gender `F` and language `English`. The `Translations` words are filled in |
| 18 | Customers get picture `NO Picture`. `Orders BO Message Original` is set to `Orders BO Message`. Options get the nine points titles and an empty state, zip and country |

- **A layout 13 file has every order marked delivered.** That is the
  layout v5.8.30 wrote. The step that reads the older mark is only for
  files before 13, and a layout 13 file has no `Orders Delivered` yet, so
  the step after it marks every row `Y`. v5.8.30 itself saved every order
  as delivered, so little is lost.
- **Stock moves before the baseline update.** That update is the last
  thing the upgrade does, so a campaign product with stock gets an
  inventory row of its own, at its own last price.
- A database whose number is above 18 is refused: "Your current
  database was created with a later version of AV4." "Please uninstall
  AV4 and Download and Install the current version."

## Files

- The open dialog lists `*.AV4BK`, `*.AV4DB`, `*.MDB` and `*.AV4WK`.
  `.AV4BK` is new.
- Saved grid layouts go in `GridLayouts.grx`, and the settings files are
  named `AV4...INI.600`, beside the database.

## Not known yet

- How `Orders Special Price` changes a line's total, if it does. The
  field is saved with every order row and can be typed in the order
  grid, and the Columns menu shows and hides it.
- What `Inventory Delete Flag` and `ExeHistory`'s `Comments` hold in
  practice, and whether English rows are ever written to `Translations`
  (the program reads them, but only makes Spanish, French and Custom).

A database saved by 5.12.8 would settle the first two:
[to-do](../../issues/check-the-port-against-a-5-12-8-database.md).
