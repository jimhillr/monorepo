# White-box review of version 6 against the original, second pass, 2026-12-26

The [first pass](2026-12-26-white-box-review.md) read the order, customer,
product lookup and earnings rules. This pass read everything it left:
payments and campaign totals, the starting options, product file import,
the importer for old databases, and the desktop program. It is still
step 1 of the [road to 6.0](../../issues/side-by-side-parity-with-the-5-12-8-demo.md).

Nothing here comes from a customer's database. Original file names are
those in [source files](../legacy/source-files.md).

## What was read

Both sides, line by line:

- Payments: `AV4_Payments.bas` and the payments and balance parts of
  `Av4_Customer.Frm` against `core/src/payments.rs`.
- Campaign totals: `Ms_CampaignTotals` in `Av4_ActiveReports.frm` and the
  Totals Due grid of `Av4_Totals.frm` against `core/src/totals.rs`.
- Starting options: `OptionNew`, `CampaignIncrement` and
  `CampaignDecrement` in `cOption.cls`, and the earnings defaults,
  against `core/src/db/defaults.sql`, `db/mod.rs` and `campaign.rs`.
- Product file import: `Cmd_Import_Click` in `Av4_Utilities.frm` against
  `core/src/products/import.rs`.
- The importer: `Gs_Upgrade_DB`, `Gs_Repair_Nulls`, the
  `Gs_Set_Defaults_` family, `Convert_Payments2` and
  `Update_Product_Baseline` in `Av4_Load.bas` against `import/src`
  (upgrade, repair, conform, check, write). The file reader in
  `import/src/jet` was not read again; it was checked against real files
  when it was written.
- The desktop program: `Av4_Main.Frm`, `Main` and the last-used code in
  `Av4_Load.bas`, and the database name, backup, restore and clean-up
  code in `Av4_Common.bas`, against `desktop/src`.

Not read: the side-by-side suite (`av4/parity`), and the order rules
another piece of work is adding (open, change, copy and delete).

## Fixed in this change

| Where | The original | Version 6 before | Now |
| --- | --- | --- | --- |
| The sign of a payment | Stored as typed, unless the "Auto Enter Payment Negative Sign" box is ticked: then an amount above zero is made negative | Always the typed amount times -1, so a typed -20.00 was stored as +20.00 | `payments::stored_amount` follows the box; a refund is typed with the box unticked |
| A campaign's balance on the Customers screen | Adds every order and payment of the campaign, and those before it, into five sums, with "Order Total" or "N Orders Total" as the caption | Not there | `payments::campaign_sums` |
| The TOTAL row, when looked for | Any mix of capitals | Capitals only | Any mix |
| Import: a delivery date in the old column | Moved into the new column when an old database is upgraded | Lost | Kept |
| Import: two products with the same year, campaign and number | The second is left out when the product list is rebuilt | Both kept | The second is left out, and the import report counts it |
| Import: a two-digit year in an old order | 0 to 29 is 2000 to 2029, 30 to 99 is 1930 to 1999 | Read as the year 0 to 99 | As the original |
| A database name with ".ZIP" in it | "Zip files can not be opened as a database." | Taken as a name | Refused in those words |
| Restore onto a file that is there | "Restore To Database Already Exists. ..." | Another message | The original's words |
| After a restore | Only the restored database is remembered as last used | The database that was open went onto the last-ten list too | As the original |
| When a set-aside backup is old | Before the start of the same day a month back; a day the month before lacks runs on into the next month | A month back to the minute, held to the month's last day | As the original |
| A database with SAMPLE in its name | A registered copy warns after each File menu command | No warning | Warns |
| A dash in a six-character catalog number | Put in when Visual Basic's `IsNumeric` says the six are a number, so "12.345" becomes "12.-345" | Six digits only | Asks `text::is_numeric` |

Each has a test named for its requirement (AVF-064, AVF-060, AVF-007,
AVF-008, AVF-109, AVF-070, AVF-024). `text::is_numeric` and `text::val`
are new and are the first half of the
[numbers to-do](../../issues/numbers-read-the-way-visual-basic-read-them.md).

## Found faithful

- Campaign totals: every sum, the rows it leaves out, the report's
  lines and the Totals Due grid.
- The starting options and the earnings table of a new database, and
  stepping the campaign forward and back across a year.
- Product file import: the respelling of catalog numbers, what is added
  and what is updated, and the baseline step after it.
- The importer's upgrade steps for layouts 2 to 13, the repair of empty
  fields, the options and customer defaults, the payments conversion and
  the product baseline.
- The main window's title, status line, last-ten list, backup name and
  the questions around New, Open, Backup and Restore.

## Gaps written as to-dos

- [The payments tab of the Customers screen](../../issues/customers-screen-payments-tab.md):
  Paid in full, the previous balance list, the order number check and a
  new row's starting values.
- [Main window leftovers](../../issues/main-window-leftovers.md) gained
  four: starting by double-clicking a database, the opening picture, the
  decimal symbol warning, and an empty last-used entry.
- [Read product files](../legacy/products.md#importing-a-product-file): what 5.12.8
  does with a product file from before products had a campaign.
- [Reports](../../issues/reports.md): the amount on the invoice's row of
  dashes.
- [Numbers read the way Visual Basic read them](../../issues/numbers-read-the-way-visual-basic-read-them.md):
  what is left after this change.
- [Text sorted the way the original's database sorted it](../../issues/text-sorted-the-way-the-original-database-sorted.md)
  was not started: it needs the order shown by a run of the demo first.

## For Jim

- **AVF-064's wording.** It says a payment is stored negative "whatever
  sign was typed". That is true only with the box ticked, and the box
  starts unticked. The requirement's wording is left alone here.
- **Backups in a folder with a dot in its name** fail quietly in the
  original and work in version 6
  ([differences, not decided](../parity-differences.md#not-decided)).

## Seen, and already tracked elsewhere

- An imported database is stamped with the newest layout while its rows
  are those of layout 13
  ([the import](../legacy/import.md), which has since done the steps to
  layout 18).
- The original's database gave duplicate products back in no promised
  order, so which of two is "the second" can differ; and its row numbers
  skip one after a dropped duplicate where version 6's do not. Neither
  changes a sum.
- `totals::typed_amount_due` takes less than `IsNumeric` did (numbers
  to-do).

## Verdict for step 2

With both passes, every rule ported so far has been read beside the
original. This pass found more than the first, and in the same kind of
place: not in the sums but at the edges, in signs, old columns, dates and
the words of messages. The side-by-side suite remains the way to find
what reading cannot, and the screens and reports still to build remain
the larger part of the road.
