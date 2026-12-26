# White-box review of version 6 against the original, 2026-12-26

Step 1 of the [road to 6.0](../../issues/side-by-side-parity-with-the-5-12-8-demo.md):
read the Rust code beside the original's v5.8.30 source and what is known
of release 5.12.8, fix what differs in rules that are already ported, and
write down what is still missing. It follows the requirements review of
2026-12-24, whose findings were fixed in the first port PR, and does not
repeat them.

Nothing here comes from a customer's database. Original file names are
those in [source files](../legacy/source-files.md).

## What was read

Both sides, line by line:

- Saving an order: `gSaveOrderRS` and `gAddBackOrders` in `AV4_Orders.bas`
  against `core/src/order` (build, store, helper, labels, rows, input).
- Customers: `Gfi_Get_Next_Customer_Number`, `gCreateNewCustomer`,
  `mDeleteCustomer` and `EvalLimitReached` in `Av4_Common.bas` against
  `core/src/customer.rs`.
- Number boxes: `Gfc_Strip_To_Currency` against `core/src/text.rs` and
  `Money::parse`.
- Order lines: the catalog number, description, stock and lower price
  parts of `Grd_Orders_BeforeColUpdate`, `Find_Lower_Prices`,
  `Ms_Add_To_Products`, `Ms_BaseLine_Products` and `GetPageNumber` in
  `Av4_Order.frm` against `core/src/products`.
- Earnings: `Ms_Earnings` in `Av4_ActiveReports.frm` against
  `core/src/earnings.rs`.

Not read this time: `core/src/payments.rs` and `totals.rs` (the earlier
review and the campaign totals work checked them), the importer
(`av4/import`, checked against real files by counts), the desktop crate
(its open guesses are in [main window leftovers](../../issues/main-window-leftovers.md)),
and the side-by-side suite, which is another piece of work.

## Fixed in this change

| Where | The original | Version 6 before | Now |
| --- | --- | --- | --- |
| A message on an item already marked P | Trimmed, then replaced by the text as typed, so spaces at the ends stay | Trimmed when the save did not process back orders | Kept as typed either way |
| Special charge and surcharge labels | Not cut. The field held 30 characters in 5.8.30 and holds 255 in 5.12.8, so a percent surcharge such as a twenty-character name with "12.125%" is saved whole | Cut at 30 | Held to 255, the field's width. Discount and tax labels are still cut at 30, as the original cut them |
| The answer to "how many from stock" | `Abs(Val(answer))` into a whole number: `Val` drops spaces, tabs and line feeds anywhere and reads a power of ten, so "1e2" is 100 and "1 2" is 12 | "1e2" read as 1, and only spaces were dropped | Reads both as the original did |

Each has a test named for its requirement (AVF-047, AVF-097, AVF-072).

## Found faithful

- The item loop of an order save: blank line rule, the count of regular
  items, what B, U, P and S do with and without processing, the zeroed
  amounts, the back order message with its quantity and price, line
  discounts and each line's share of a whole-order discount, tax and
  savings messages, and both dates.
- The rows after the items, in order, with their words, flags, amounts
  and the row number a dropped discount row still uses; the three
  processing charge modes; tax on tax and tax after discounts; the
  switches row; the grand total; the savings row.
- Back orders: the order they join (highest number in the chosen
  campaign, or 1), moved items first, the joined order's own switches,
  one-time discount and special charge, its new date, its cleared
  delivered tick, the sort, and the lowest unused number it is saved
  under.
- The business helper's discount rows.
- New customer values, numbering, deletion (with the declared change that
  payments go too), and the evaluation count.
- Product lookup by number in three spellings and by description, which
  cells are filled, the baseline catalog, stock moved onto the baseline
  product, the three past campaigns and their wrap into last year, the
  lower price question and what taking it changes, and what saving a
  line does to the product list.
- Earnings: both sums, the level picked, the binary rounding, the
  "Missing Description" line and the title.

## Gaps written as to-dos

- [Numbers read the way Visual Basic read them](../../issues/numbers-read-the-way-visual-basic-read-them.md):
  the original's `IsNumeric` and `Val` take more than plain digits, and
  the order cells lean on both.
- [Text sorted the way the original's database sorted it](../../issues/text-sorted-the-way-the-original-database-sorted.md):
  the port sorts by lower-cased text; the original's database had its
  own order for punctuation and accents.
- Open, change, copy and delete an order: AVF-053, AVF-056 and AVF-059
  had no code in `av4_core`. Done since; see
  [Opening, changing, copying and deleting an order](../legacy/saved-orders.md).
- [The stock question after a typed description](../../issues/stock-question-after-a-typed-description.md):
  an oddity of the original that the Order entry screen has to repeat.

## Seen, and already tracked elsewhere

- Rows that are not items: the original never set some fields on them
  (business helper number, discount applied, the messages), so its
  database holds nothing there where version 6 holds 0 or empty text.
  The side-by-side suite's list of differences has this as an open
  question for Jim.
- The screens, reports, registration, inventory, order line notes and
  special price, lookup marks through a save, import of layouts 14 to
  18 and product files each have their own to-do.
- What release 5.12.8 does that its text cannot show (special price on a
  line total, layouts 14 to 17) waits for
  [a database saved by 5.12.8](../../issues/check-the-port-against-a-5-12-8-database.md).

## Verdict for step 2

The rules that are ported match the original closely; this pass found
three small differences in about 4,300 lines, all at the edges of typed
text. What stands between here and "ready" is not the sums but the parts
that are not built: every screen behind the main window, the reports,
and the order rules above. The side-by-side suite can already be aimed
at the saved rows of orders, customers, products and stock.
