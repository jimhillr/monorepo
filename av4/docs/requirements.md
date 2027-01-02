# AV4 requirements

What the original AV4 did that the port must do, written from its source
(v5.8.30) and help pages. [docs/legacy](legacy/README.md) maps the
original; [order math](legacy/order-math.md) explains the sums.

Numbers are grouped: database 001 to 009, campaigns 010 to 019, customers
020 to 029, orders 030 to 059, payments 060 to 069, products 070 to 079,
reports 080 to 089, options, totals and utilities 090 to 099, the look
100 to 109, privacy and platform 110 to 119, and what release 5.12.8
added over the source 120 to 139. There is no source for 5.12.8; those
requirements are written from the program itself
([layout 18](legacy/layout-18.md),
[its windows and menus](legacy/menus-5-12-8.md)).

The requirements with a test in `av4_core` are listed in
[evals.toml](../evals.toml): the database, campaigns, customers, order
sums, saved rows, back orders, payments and products. The rest wait for their step
in the [plan](decisions/0001-port-av4-to-rust.md). Where the port differs
from the original on purpose, the requirement says so in its Why: AVF-009
(Jim: card details encrypted) and AVF-022 (Jim: a deleted customer's
payments go too).

## AVF-001: A new database has every table the original had

- Priority: must
- Why: A representative's customers, orders, payments, products and settings
  all need somewhere to live, and an old database has to fit when it is
  imported.
- Accept: a new database has the 14 tables of the original's layout 13
  (customers, orders, payments, products, options, earnings, helper
  percents, totals, expenses, mileage, comments, notes, dates, version)
  and the three that release 5.12.8 added (AVF-120, AVF-121), with a
  column for every original field except those listed as left out in
  docs/legacy/database.md and docs/legacy/layout-18.md.

## AVF-002: Money is kept exactly, to four decimals

- Priority: must
- Why: A representative's books must add up. The original used a fixed
  four-decimal type, and a floating-point port would drift by cents.
- Accept: 0.10 + 0.20 is exactly 0.30; a thousand one-cent amounts add to
  exactly 10.00; a tax rate of 8.375 is stored and read back as 8.375.

## AVF-003: A new database starts with the original's settings

- Priority: should
- Why: A representative starting fresh sees the same starting point as
  before: campaign 1 of this year, a 0.75 processing charge, the same
  messages.
- Accept: a new database's options are campaign 1 of the current year,
  representative "My Name", processing charge 0.75, tax names TAX1 and TAX2
  at 0%, order title "* * * C u s t o m e r O r d e r * * *", print sequence
  PAGECAT, messages "Thank You", "** Back Ordered **", "** Unavailable **"
  and "** Substitution **", product lookup over 2 past campaigns, last
  campaign of the year 30, margins ".75 Inches".

## AVF-004: A new database starts with Fixed and Regular earnings

- Priority: should
- Why: Earnings are worked out from these levels, and the original shipped
  with the company's standard ones filled in.
- Accept: a new database has earnings type F "Fixed" (20% at any sales) and
  R "Regular Items" (0% to 24.99, 20% to 134.99, 30% to 269.99, 35% to
  399.99, 40% to 874.99, 45% to 1,499.99, 50% above).

## AVF-005: Each year has thirty campaigns, made once

- Priority: must
- Why: Totals are kept per campaign. The original made a year's thirty rows
  the first time the year was used.
- Accept: a year first used gets totals rows for campaigns 1 to 30; using
  the year again adds none.

## AVF-006: A database says which layout it has, and a newer one is refused

- Priority: must
- Why: The original brought an older database up to date when it was
  opened, after asking and after a backup. Version 5.12.8 refuses a file
  made by a later version ("Your current database was created with a
  later version of AV4."); 5.8.30 had no such check.
- Accept: a new database reports layout 18, the layout of release
  5.12.8; a database of an older layout
  of this app is upgraded in place only after the user agrees and a backup
  has been written, and not at all if the backup fails; a file reporting a
  newer layout is refused with a message naming both numbers.

## AVF-007: A database from the original can be opened

- Priority: must
- Why: Customers have years of customers, orders and payments in their
  `.AV4DB` file. The original upgraded every older layout itself, step
  by step: to 13 in the source, and to 18 in release 5.12.8.
- Accept: a `.AV4DB` file of any layout the original could upgrade (up to
  18) is imported into a new database with the same customers, orders,
  payments, products, options, earnings, totals, expenses, mileage,
  comments, notes and dates, each older layout getting the same changes
  the original's upgrade made, including payments moved out of the orders
  table for layouts before 13 and the steps to 18 (AVF-126); every order's grand total and every
  customer's balance are the same before and after; the old file is not
  changed.

## AVF-008: A database can be backed up and restored

- Priority: must
- Why: The original offered Backup and Restore on the File menu and on exit,
  and representatives rely on it.
- Accept: Backup asks where, and writes the database there as its name with
  "_Backup" added; a backup of that name already there is first renamed
  with its date and kept for a month. On exit, the Backup Options box
  decides: Auto writes a backup beside the database without asking, Manual
  shows the Backup window first, None does neither. Restore asks for a backup, then for
  the name of a new database, builds that new database from the backup and
  closes the program so it can be started on it; the database that was open
  is not changed. A backup file cannot be opened as a working database by
  mistake.

## AVF-009: Card details are only ever stored encrypted

- Priority: must
- Why: The original let a representative keep a customer's card details.
  Jim, 2026-12-24, chose to keep that box and encrypt what it saves, so a
  copied or stolen database file does not give the cards away.
- Accept: the Customers screen keeps its card details box; what is typed
  there is saved only in encrypted form, with the key kept outside the
  database file; no table has a column that holds a card number, expiry or
  cardholder name in the clear; card details from an imported database are
  encrypted on the way in; they never appear in a report, export, backup
  name, log or error message.

## AVF-010: Next campaign stops at 30

- Priority: must
- Why: The original had room for thirty campaigns a year and stepped no
  further.
- Accept: stepping forward from campaign 29 gives 30; stepping forward from
  30 changes nothing; the year never changes by stepping.

## AVF-011: Previous campaign stops at 1

- Priority: must
- Why: As above, at the other end.
- Accept: stepping back from campaign 2 gives 1; stepping back from 1
  changes nothing; a new database is in campaign 1.

## AVF-012: The title bar names the campaign, year and version

- Priority: should
- Why: It is how a representative sees at a glance which campaign they are
  working in and whether the copy is registered.
- Accept: the main window's title reads "AV4  (Campaign 5 For 2007) -
  Version 5.8.30 Registered" for campaign 5 of 2007 in a registered copy of
  version 5.8.30, with two spaces after AV4, and ends in " Evaluation" in
  an evaluation copy; with no campaign set it is only "Registered" or
  "Evaluation". The Rust program is AV4 version 6 (Jim, 2026-12-24), so
  its own title reads "Version 6.0.0".

## AVF-020: A new customer gets the lowest unused number

- Priority: must
- Why: Representatives know customers by number, and the original reused the
  number of a deleted customer.
- Accept: with customers 1, 2 and 4, the next new customer is 3; with 1, 2
  and 3 it is 4; with none it is 1.

## AVF-021: A new customer starts with the original's values

- Priority: should
- Why: The same starting point as before saves the same typing.
- Accept: a new customer has first name "New Customer", 1 brochure, status
  Active, a mailing label, the processing charge on, today as "customer
  since", and a 0% helper percent for each earnings type.

## AVF-022: Deleting a customer removes everything about them

- Priority: must
- Why: A deleted customer's number is given to someone new. The original
  left their payments behind, which the next customer with that number
  inherited. Jim, 2026-12-24, chose to delete the payments too.
- Accept: after deleting a customer, no order, payment, note, comment, date
  or helper percent of theirs remains, other customers' records are
  untouched, and the user is told how many of each were removed.

## AVF-023: Names keep their apostrophes and quotes

- Priority: should
- Why: The original saved a name exactly as typed. It swapped ' and " for
  ? in two places only: the "Customer Update for" line on the Customers
  screen, and what is typed into Search, where ? stands for any one
  character.
- Accept: a customer saved as O'Brien, or with a nickname in double quotes,
  reads back exactly as typed; the "Customer Update for" line shows
  O?Brien; searching for O'Brien finds O'Brien and any name with one other
  character in the apostrophe's place.

## AVF-024: Number boxes keep only the number

- Priority: should
- Why: Representatives type phone numbers and amounts with brackets, dollar
  signs and commas; the original stripped them.
- Accept: "(555) 123-4567" is kept as 5551234567; "$1,234.50" is read as
  1234.50; "-5" and "5-" are both read as -5; in a signed number box a
  minus sign anywhere makes the number negative; an amount box holding no
  number is not saved and the user is told, where the original showed its
  error box.

## AVF-025: Customers can be found and filtered

- Priority: must
- Why: A representative with hundreds of customers has to find one quickly.
- Accept: customers can be listed by number, first name or last name,
  filtered to Active, Closed, Deleted or All, and found by any part of a
  name, address, phone or email.

## AVF-026: A tax-exempt customer's lines start untaxed

- Priority: must
- Why: The original let a customer be marked tax exempt, and it changes
  what they pay.
- Accept: on an order for a customer marked tax exempt, every new line
  starts with both tax boxes unticked and looking a product up does not
  tick them; saving that order does not change the product's own tax
  settings.

## AVF-027: A customer's discount can start on each line

- Priority: should
- Why: The original's "Apply as Line Item Discount" on the customer.
- Accept: for a customer with that box ticked, each new order line starts
  with the customer's discount percent as its line discount.

## AVF-028: Dates to remember are kept and announced

- Priority: should
- Why: Representatives keep birthdays and anniversaries per customer.
- Accept: a customer's dates are kept with the number of days of notice
  for each; dates coming due within their notice are shown when the
  program starts; a date that has passed rolls forward to next year as the
  original's did.

## AVF-030: A line total is the priced quantity times the price

- Priority: must
- Why: It is the base of every other sum. The priced quantity can differ
  from the quantity delivered ("3 for the price of 2").
- Accept: 3 at 4.99 is 14.97; 3 delivered with 2 priced at 4.99 is 9.98; a
  price typed with more than two decimals is saved to the cent.

## AVF-031: A half cent rounds to the even cent

- Priority: must
- Why: The original rounded this way everywhere, so every discount and tax
  depends on it to match.
- Accept: 2.5 cents rounds to 2 and 3.5 cents to 4, for amounts above and
  below zero; 10% off 0.25 is 0.02 and 10% off 0.35 is 0.04.

## AVF-032: A line discount comes off its own line

- Priority: must
- Why: Representatives discount single items.
- Accept: a 20.00 line at 15% shows "(Discount 15% for $-3.00)"; the order
  shows "** Line Item Discounts" with the sum of them; the line total itself
  stays 20.00; an order with no line discount has no such row. A
  discount that is half a cent on paper follows the original's binary sum,
  not the even cent: 50% off 17.99 is 8.99 and 50% off 8.21 is 4.11, while
  50% off 5.99 is 3.00.

## AVF-033: A customer's discount skips lines that have their own

- Priority: must
- Why: A line is never discounted twice.
- Accept: with a 10% customer discount, a 20.00 line that has its own
  discount and a 30.00 line that has none give "** Special Discount 10%" of
  -3.00; unticking Discount on the order leaves it off.

## AVF-034: A discount typed for this order only replaces the customer's

- Priority: must
- Why: A one-time offer should not need the customer's record changed.
- Accept: with a 10% customer discount and 5% typed for this order, the
  order shows "** Special Discount 5%" and takes 5%.

## AVF-035: The processing charge is added once per order

- Priority: must
- Why: It is how representatives recover their order fee.
- Accept: an order gets "** Processing Charge" for the amount in Options
  when that amount is over 0, the order's Charge box is ticked, the subtotal
  is not 0 and the customer is marked as paying it; if any one of those
  fails there is no charge.

## AVF-036: An order of only back orders can skip the charge

- Priority: should
- Why: A customer should not pay the charge twice for items that arrive
  late. The original asked each time.
- Accept: when every item on an order is back ordered, unavailable or
  already processed, the user is asked whether to leave the processing
  charge off, and the answer is followed; one regular item is enough to
  charge without asking.

## AVF-037: Tax 1 is charged on the taxed lines

- Priority: must
- Why: Sales tax must match what the original charged, to the cent.
- Accept: 7% tax on a taxed 10.00 line and an untaxed 5.00 line is 0.70,
  shown as "** TAX1 7%"; 8.25% of 123.94 is 10.22 and 8.375% of 4.12 is
  0.34, as the original computed them; unticking Tax on the order, or a rate
  of 0, leaves the row off.

## AVF-038: Tax 2 has its own rate and can be charged on tax 1

- Priority: must
- Why: Canadian representatives charge two taxes, and one was charged on top
  of the other.
- Accept: with tax 1 at 5% and tax 2 at 7.5% on 100.00, tax 2 is 7.50, or
  7.88 when Options says tax 2 includes tax 1; a line ticked for tax 1 only
  is left out of tax 2.

## AVF-039: Tax can be worked out after discounts

- Priority: must
- Why: Some places tax the discounted price. The original had an option for
  it.
- Accept: with 8% tax, a 100.00 line with 10% off and a 50.00 line under a
  20% customer discount: tax is 12.00 before discounts and 10.40 after.

## AVF-040: A customer's own tax rate replaces the one in Options

- Priority: must
- Why: Customers in another county or province are taxed at their own rate.
- Accept: with 8% in Options and 5% on the customer, the order is taxed at
  5% and says so; a customer rate of 0 means the Options rate.

## AVF-041: The processing charge is taxed only when Options says so

- Priority: must
- Why: Whether the fee is taxable differs by place, and by tax.
- Accept: with 8% tax on a 100.00 order and a 0.75 charge, tax is 8.00, or
  8.06 when Options says tax 1 applies to the charge; tax 2 has its own
  setting.

## AVF-042: Special charges, credits and surcharges are added as set

- Priority: should
- Why: Representatives add shipping, take off a credit, or add a standing
  surcharge.
- Accept: a 3.50 charge typed as "Shipping" shows "** Shipping" 3.50; a
  credit is typed as a negative amount; a flat amount and a flat percent of
  the subtotal from Options are added when their boxes on the order are
  ticked.

## AVF-043: The grand total is the sum of the rows above it

- Priority: must
- Why: The customer checks the invoice by adding it up.
- Accept: the grand total equals the subtotal plus every discount, charge
  and tax row; the subtotal equals the sum of the line totals; the worked
  example in docs/legacy/order-math.md comes to 85.49.

## AVF-044: An order is saved as the original's rows, in its order and words

- Priority: must
- Why: Invoices, reports and imported orders all read these rows.
- Accept: a saved order is its items, a dashed line, "**  Sub Total", then
  each of line discounts, special discount, processing charge, tax 1, tax 2,
  special charge and surcharges that applies, then "**  Grand Total", each
  marked with the original's flag. Items are saved sorted by page then
  catalog number, without regard to case, unless the print sequence option
  is "as entered". Discount and tax labels are cut at 30 characters. Every
  row is stamped with when it was saved and whether the order is marked
  summarized, every row but the switches row is marked to print on the
  invoice, and every item carries the customer's business helper number.

## AVF-045: An order remembers its switches

- Priority: must
- Why: Opening a saved order must show the boxes as they were, or saving it
  again changes its total.
- Accept: a saved order keeps whether Charge, Discount, Tax, Flat Amount and
  Flat Percent were ticked and the discount typed for that order, and gives
  them back when opened.

## AVF-046: A back ordered item moves to the next order

- Priority: must
- Why: It is how representatives carry late items forward without retyping.
- Accept: when an order is processed, an item marked B stays on it with
  "** Back Ordered ** 2@4.99" (quantity and price always kept, within 50
  characters) and with its quantity, price, discount and total all 0, so
  it can never be charged there again. A copy at full price, marked so it
  is not moved again and with no message, joins the customer's
  highest-numbered order in the campaign chosen, or starts order 1 there.
  That order is worked out again from all its items with its own switches,
  one-time discount and special charge, is dated today and loses its
  delivered tick.

## AVF-047: Unavailable and substituted items get their messages

- Priority: must
- Why: The invoice has to say why an item is missing or different.
- Accept: when an order is processed, an item marked U stays on it with
  the unavailable message and with its quantity, price, discount and total
  all 0; an item marked S keeps its price and gets the substitution
  message; an item already processed keeps the message it has; a message
  typed on any other line is not kept.

## AVF-048: Blank lines are not saved

- Priority: should
- Why: Representatives leave gaps in the grid.
- Accept: a grid line is saved only when its page, catalog number, product,
  shade or size has text, or its quantity or price is not 0; a line with
  only a price quantity, discount, flag or tax tick is not saved.

## AVF-049: An order gets the customer's lowest unused number

- Priority: must
- Why: Orders are known as the customer's first, second or third of a
  campaign.
- Accept: a customer's first order in a campaign is 1, the next 2; numbers
  start again for each campaign and each customer; a deleted order's number
  is used again.

## AVF-050: Savings against regular prices can be shown

- Priority: could
- Why: It shows the customer what the offers saved them.
- Accept: when Options says to show savings, an item priced under its
  regular price reads "Saved $4.00 off reg price of $20.00" and the order
  ends with "** Total Savings $4.00"; the grand total is unchanged.

## AVF-051: Each line's tax can be printed on the order

- Priority: could
- Why: Some representatives show tax per item.
- Accept: when Options says to print tax sums, a 10.00 line at 8.25% and 2%
  reads "TAX1 .82 TAX2 .20".

## AVF-052: A business helper's discount is shown on their invoice

- Priority: should
- Why: Some representatives have helpers who earn a percent of what they
  sell.
- Accept: a helper's order shows a discount row per earnings type, worked
  from every order in the campaign whose helper is this customer, at the
  percent set for that type and on the discounted total when the customer
  is set that way, with the type's name on the row; a helper with two
  orders in a campaign gets the same rows on both, as in the original.

## AVF-053: Changing an order saves it again as a new one

- Priority: must
- Why: It is how the original edited an order, and it decides which order
  a payment belongs to.
- Accept: saving a changed order deletes the saved one and saves the grid
  as an order in the current campaign under the customer's lowest unused
  number, keeping the date it was first entered; deleting an order removes
  its rows; in both cases the payments recorded against that order number
  are left as they are.

## AVF-054: Back orders are processed when a line is flagged

- Priority: must
- Why: The original decided this at every save.
- Accept: a save processes back orders when any line is flagged B, S or U;
  the campaign for back orders starts as the next campaign, going to
  campaign 1 after the year's last campaign number set in Options; a save
  is stopped with the original's message unless that campaign is later
  than the current one.

## AVF-055: Saving an order keeps the product list up to date

- Priority: should
- Why: Representatives build their product list by typing orders.
- Accept: each saved line with a catalog number, a description and no flag
  adds that product to the current campaign or updates it, changing its
  price only when "override product price" is on, and updates the baseline
  catalog; a line priced from a past campaign or sold from stock updates
  only the baseline catalog; the order's nine points boxes are saved to
  the customer.

## AVF-056: An opened order comes back as it was typed

- Priority: must
- Why: Orders are opened to be corrected and reprinted.
- Accept: opening an order fills the grid with its item rows only and
  restores its switches, one-time discount, special charge, entered date,
  delivered and summarized ticks from the saved rows, shows when it was
  last changed, and warns when any switch is off.

## AVF-057: A new order line starts with the original's values

- Priority: should
- Why: Most lines are one regular item, taxed.
- Accept: a new line starts with quantity 1, price quantity 1, earnings
  type R, the current campaign as the campaign it is from, and both taxes
  ticked (see AVF-026 and AVF-027 for the customer's own settings).

## AVF-058: Order cells are checked and shaped as they are typed

- Priority: should
- Why: The original caught slips at the keyboard.
- Accept: a line discount is from 0 to 100; a price is within plus or minus
  9,999.99; a quantity is a number, with a warning when negative, and is
  copied to the price quantity; the regular price starts as the price; the
  flag is blank, B, U, P or S; an earnings type not in Options becomes R; a
  page that is a number is padded to three digits; with the "order entry
  dash" option a six-digit catalog number becomes 123-456.

## AVF-059: An order can be copied, and shows its running total

- Priority: could
- Why: Both were on the original's order screen.
- Accept: an order can be copied to a new order; the status bar shows the
  order's total as lines are typed; "Set Order as Summarized" marks the
  order as already through the Order Summary.

## AVF-060: A payment comes off what the order owes

- Priority: must
- Why: It is the customer's balance.
- Accept: a 20.00 payment on a 30.75 order leaves 10.75; paying the rest
  leaves 0; a payment counts only for the order it was made against.

## AVF-061: A balance is named Paid In Full, Credit Due or Balance Due

- Priority: must
- Why: The invoice says it in these words.
- Accept: a balance of 0 reads "**  Paid In Full", below 0 "**  Credit Due"
  and above 0 "**  Balance Due ", spaced as the original spaced them.

## AVF-062: What is owed from earlier campaigns can be shown

- Priority: should
- Why: A representative collecting on delivery wants the whole amount on one
  invoice.
- Accept: when Options says to show balances and the customer owes or is
  owed anything, the invoice adds "** Previous Campaign Balance" (all
  earlier campaigns, earlier years included) and "** Combined Campaign
  Balance"; later campaigns are not counted.

## AVF-063: Payments are numbered within a customer's campaign

- Priority: should
- Why: Payments are listed in the order they were taken.
- Accept: a customer's payments in a campaign are numbered 1, 2, 3 across
  all their orders in it, and start again in the next campaign.

## AVF-064: A payment is kept as a negative amount

- Priority: must
- Why: Every balance in the original adds payments to totals, and imported
  payments are stored that way.
- Accept: a payment typed as 20.00 is stored as -20.00 whatever sign was
  typed; "Paid in full" records the order's total times -1.

## AVF-070: A product is found from this campaign or the baseline catalog

- Priority: must
- Why: Typing a catalog number should fill in the item.
- Accept: typing a catalog number on an order looks the product up in the
  current campaign, then in the baseline catalog (the products kept under
  no campaign), matching the number as typed, without its dash, and with a
  dash added; a description typed on a line with no catalog number finds
  the product the same way; capitals and small letters count as the same;
  only cells that are still empty are filled; a line priced from the
  baseline catalog is marked so until the order is saved.

## AVF-071: A lower price in a past campaign is offered

- Priority: should
- Why: Customers ordering late expect the sale price.
- Accept: with Options set to look back 1 to 3 campaigns (0 turns it off),
  each of those campaigns, going back into last year past campaign 1 by
  the year's last campaign number, is checked in turn for a lower price
  than the one found and the user is asked; on Yes the line takes that
  price, its page reads "C#nn-ppp" and it is marked as from that campaign.

## AVF-072: Stock on hand goes down as it is sold

- Priority: should
- Why: Representatives keep stock and sell from it.
- Accept: when a catalog number is typed and that product has stock on
  hand, the user is asked how many to take from stock; that amount comes
  off the baseline product's quantity on hand at once, the line is marked
  as from campaign 99 and its quantities become the amount taken;
  deleting such a line offers to put the amount back; the Inventory
  report lists what is left.

## AVF-073: A product file can be imported

- Priority: should
- Why: Typing a whole brochure is hours of work. SierraSoft supplied each
  campaign's products as a file.
- Accept: a product file (`.AV4PD`, or a `.ZIP` holding one) adds its
  campaigns' products to the catalog without changing customers or
  orders; the user first chooses catalog numbers with or without dashes
  and the product list and saved order lines take that spelling; a
  product already in its campaign takes the file's values and keeps its
  stock on hand; the file's baseline products are left out; a file from
  before products had campaigns goes into a year (2000 to 2099) and
  campaign (1 to 30) the user types; afterwards the baseline catalog has
  every imported product at its regular price.

## AVF-080: The twenty reports of the original are there

- Priority: must
- Why: Representatives run their business from them.
- Accept: Reports offers Orders, Campaign Totals, Order Summary, Campaign
  Summary, Customers, Brochures, Labels, Inventory, Discounts, Expenses,
  Earnings, Annual Summary, Payment Summary, Statistics, Call Back, Helper
  Summary, Dates, Points, Mileage and Notes, each with the original's
  filters and sort orders.

## AVF-081: The customer's invoice reads like the original's

- Priority: must
- Why: It is what the customer is handed.
- Accept: the Orders report prints, per order, the title lines, the
  representative's and customer's details, each item with its messages, the
  total rows in order, the payment and balance lines, and the thank-you
  message, in the print sequence set in Options.

## AVF-082: The order summary adds up what to order from the company

- Priority: must
- Why: It is what the representative sends in each campaign.
- Accept: the Order Summary has three choices: regular items (no flag,
  price 0 or more), returns (no flag, price below 0) and back orders now
  arriving (flag P with no message); lines flagged B, U or S are in none of
  them; it can be limited to orders not yet summarized, and printing it
  marks the orders it listed as summarized.

## AVF-083: A report can be previewed, printed, exported and emailed

- Priority: must
- Why: The original could preview, print, export and email every report.
- Accept: every report opens in a preview, prints on Letter or A4 with the
  margins set in Options, and can be saved or emailed as PDF, Excel, RTF,
  HTML, text or TIFF.

## AVF-084: Mailing labels print on the four label sizes

- Priority: should
- Why: Representatives label brochures.
- Accept: Labels prints on each of the original's four label layouts, for
  customers marked to get a label.

## AVF-090: Options holds every setting the original's did

- Priority: must
- Why: Each representative set the program up for their own taxes, charges
  and wording.
- Accept: Options shows and saves every setting in the options table, on
  tabs in the original's order.

## AVF-091: Campaign totals and earnings match the original

- Priority: must
- Why: It tells the representative what they made and what they owe the
  company.
- Accept: for a campaign, total sales are added across every earnings type
  marked "include in sales total"; that one total picks the level in each
  type's own table (the first level it is less than or equal to); earnings
  for a type are its percent of that type's sales, rounded to the cent;
  lines flagged P are left out, and returns are counted only when the box
  is ticked; the result and the amount due match the original for the same
  orders.

## AVF-092: Expenses and mileage are kept per campaign

- Priority: should
- Why: They are the representative's tax records.
- Accept: an expense has a date, description, payee, category and amount in
  a campaign; a trip has a date, reason, from, to and odometer readings;
  both appear on their reports.

## AVF-093: Old campaigns can be deleted

- Priority: should
- Why: Databases grow for years. The original could clear a year out.
- Accept: Utilities deletes the orders, payments and comments of a chosen
  year or campaign after asking; products, and customers by status, are
  separate choices; what a customer still owed in a deleted campaign no
  longer counts in their previous balance, as in the original.

## AVF-094: The database can be backed up on exit, compacted and repaired

- Priority: should
- Why: They were on the original's menus and representatives use them.
- Accept: "Backup DB on Exit" and "Compact DB on Exit" are ticks on the
  menu that are remembered; Repair and Compact can be run from the menu.

## AVF-095: Numbers read the same whatever the computer's region

- Priority: should
- Why: The original warned at start when Windows used a comma as the
  decimal symbol, because its sums went wrong.
- Accept: amounts are typed, stored and shown with a point as the decimal
  symbol on every system, or the user is warned at start as the original
  warned.

## AVF-096: The last database and folders are remembered

- Priority: should
- Why: Representatives open the same file every day.
- Accept: the program opens the database used last, and Backup and Restore
  start in the folders used last.

## AVF-097: Text fits the original's field lengths

- Priority: should
- Why: Reports and labels were laid out for them, and an exported or
  re-imported file must fit.
- Accept: no more can be typed in a box than the original field held
  (product 30, page 8, catalog number 10, messages 50, and the rest as
  listed in docs/legacy/database.md). Text that reaches an order
  longer than that is cut when the order is worked out; there product,
  shade and size are cut at 255, the width the last releases gave them.

## AVF-098: Utilities does the original's batch jobs

- Priority: should
- Why: They save a representative retyping at the end of a campaign.
- Accept: Utilities can process shorts, apply invoice updates, mark orders
  paid in full, clear payments, mark orders delivered, import customers
  from another AV4 database, a CSV file or TimeSaver, export, and delete
  customers by status, each as the original did.

## AVF-099: Histories, search and the summary screens are there

- Priority: should
- Why: They are how a representative looks back.
- Accept: customer and order histories, Search, and the Campaign, Order and
  Payment Summary screens show what the original's showed; report fonts
  and grid layouts can be set back from the Misc menu.

## AVF-100: The main window has the original's buttons and menus

- Priority: must
- Why: Jim: "Try to keep the visuals exactly as they are." Long-time users
  find things by where they are.
- Accept: the main window shows the ten buttons of release 5.12.8
  (Customers, Products, Options, Inventory, Reports, Expenses, Utilities,
  Histories, Web Submission and Exit), Next and Previous campaign, the
  Compact DB on Exit tick, the Backup Options box (Auto, Manual, None), and
  File, Misc, Help and Register menus with the original's entries, less
  those left out in docs/legacy/screens-and-reports.md. A button or entry
  whose screen is not built yet says so.

## AVF-101: Screens keep the original's layout and wording

- Priority: must
- Why: Jim: "as similar as possible using modern technical paradigms."
- Accept: each screen has the original's fields, in the original's order and
  grouping, with the original's labels and tab names, drawn in the style of
  classic Windows controls.

## AVF-102: Windows remember their size

- Priority: could
- Why: The original did.
- Accept: a window reopens at the size it was last given, and Misc can reset
  all of them.

## AVF-103: Everything can be done from the keyboard

- Priority: should
- Why: Order entry is fast typing work, and the original's Alt-key shortcuts
  are muscle memory.
- Accept: every button and menu entry keeps its original Alt-key letter; Tab
  moves through fields in the original's order; a full order can be entered
  without the mouse.

## AVF-104: The main window is laid out by the original's own numbers

- Priority: should
- Why: Jim: "Try to keep the visuals exactly as they are." The original
  form stores where every button sits, so the port can be checked against
  it rather than against a picture.
- Accept: every button, box, link and strip on the main window sits at the
  place and size release 5.12.8's form gives it (within a pixel at the
  starting size), keeps its share of the window when the window is
  resized, and has the original's colors, caption and tool tip
  ([the numbers](legacy/main-window.md)).

## AVF-105: Buttons and menu entries follow whether a database is open

- Priority: must
- Why: The original grays out what cannot be used, so a representative
  cannot start work with no database or open a second one over the first.
- Accept: with no database open only Exit, New Database, Open Existing
  Database, Restore Backup, Import Product Database and the Misc, Help and
  Register entries can be used; with one open, the screen buttons, Next
  and Previous campaign, Close, Backup, Repair and Compact can, and New,
  Open and Restore cannot. Order This Software and the Register menu show
  only in an evaluation copy.

## AVF-106: The File menu lists the last ten databases

- Priority: should
- Why: Most representatives have one database and open it from this list.
- Accept: each database opened or made goes to the top of a numbered list
  of at most ten at the foot of the File menu, with no name twice
  whatever its capitals; the list shows only while no database is open,
  and choosing a name opens it.

## AVF-107: The main window says what is open, when, and who owns the copy

- Priority: should
- Why: It is the first thing a representative reads.
- Accept: the heading reads "Main Menu", white on blue; the yellow strip
  shows the long date and the time, to the second, with the open
  database's full name in capitals under it, or "No Database is Open.";
  the status bar says what was last done ("... has been opened
  sucessfully.", as the original spelled it); the lower strip reads
  "Registered To:" and the name once a name is registered, with the "Your
  Name ?" button beside it, and is empty before that.

## AVF-108: AV4 remembers its setup between runs

- Priority: should
- Why: The original reopened the last database and kept the exit choices,
  so starting the day is one double-click.
- Accept: AV4 keeps the last database, the last-ten list, the Backup
  Options choice, the Compact DB on Exit tick and the folders last used
  for databases and backups in its settings file, and starts with them.
  If the last run did not end properly it asks before reopening the last
  database.

## AVF-109: New and Open refuse what is not a customer database

- Priority: must
- Why: The original's checks stop a representative from working in a
  backup, a product file or a database from a later version by mistake.
- Accept: New Database refuses a reserved name (a backup, working or
  product file name) and never writes over a file that is there. Open
  refuses a missing file, a reserved name, a file that is not an AV4
  database, a product file, and a database made by a later version, each
  with the original's message, and leaves the file as it was. A database
  from the original program is recognized and the representative is told
  it has to be brought in first.

## AVF-110: AV4 works with no internet connection

- Priority: must
- Why: It is a desktop program and the data is the representative's own.
- Accept: every feature works with the network off; the app makes no network
  request unless the user asks for one.

## AVF-111: A representative's data stays on their computer

- Priority: must
- Why: Their customers trusted them with addresses and purchases, not us.
- Accept: the app sends no customer data, usage data or crash report
  anywhere; the database is a file the user can see, copy and delete.

## AVF-112: AV4 runs on current Windows

- Priority: must
- Why: The original's customers are on Windows.
- Accept: the app installs and runs on Windows 10 and Windows 11 without
  administrator rights and without installing a database engine.

## AVF-113: Registration and evaluation work as in the original

- Priority: must
- Why: Jim, 2026-12-24: "Right now I want an honest port. No actual
  changes". Customers who paid have a registration code, and it must keep
  working.
- Accept: an unregistered copy runs as an evaluation, opens on the
  original's evaluation screen and will not add a customer once it holds
  more than ten, with the original's message; a registration code that the
  original accepts for a name, typed exactly as it was registered, is accepted for
  the same name and takes effect the next time the program starts; the
  features the original once sold as "Professional" are on for everyone;
  the title bar and main window say whether the copy is registered and to
  whom; the values the check depends on are in no file of the repository.

## AVF-120: Stock kept at home has its own table

- Priority: must
- Why: Release 5.12.8 moved stock out of the product list into an
  inventory of its own, so the same item can be in stock and sold from
  stock, each sale with who bought it and in which campaign.
- Accept: a new database has an inventory table with the 14 fields of
  5.12.8 (catalog number, description, shade, size, notes, category,
  price, quantity, storage location, sold to name, sold to quantity, sold
  to campaign year and number, delete flag), empty, and with no key, so
  one catalog number can have many rows.

## AVF-121: The database keeps invoice words and a history of versions

- Priority: should
- Why: 5.12.8 keeps the invoice's words in other languages, and a record
  of which version opened the file, in the database itself. An imported
  database brings both.
- Accept: a new database has a translations table (language, key,
  description, female, male) and a run history table (run date, program
  version, database version, comments); the run history starts empty.

## AVF-122: A new database has the invoice words in Spanish, French and Custom

- Priority: should
- Why: Representatives with Spanish- and French-speaking customers print
  their invoices in those languages. The words are the original's own,
  mistakes included, so an invoice reads as it always has.
- Accept: a new database has 55 rows of invoice words for each of
  Spanish, French and Custom, keys 1 to 46 and 51 to 59, word for word
  those in docs/legacy/translations.md; Custom starts as the English
  words; French has a second wording for a man on "Customer" and
  "Customer Number"; key 1 is the date format (mm/dd/yyyy for Spanish,
  yyyy/mm/dd for French and Custom).

## AVF-123: A customer has a gender, a language and a picture

- Priority: should
- Why: 5.12.8 added the three so an invoice can be printed in the
  customer's language, worded for a woman or a man, and so the
  representative can see who they are.
- Accept: a customer has a gender, a language and a picture file; a new
  customer starts as F, English and "No Picture"; the Customers screen
  shows and changes all three, picking the picture from a jpg, gif or
  bmp file; the invoice uses the customer's language and gender
  (AVF-128).

## AVF-124: An order line and a product can carry a note and a special price

- Priority: must
- Why: 5.12.8 added a note and a special price to every order line and
  every product, saved with them. Customers' databases hold them.
- Accept: an order row and a product each have notes (up to 255
  characters) and a special price, empty and 0 to start; an order row
  also keeps its first back order message beside the current one, and
  whether the order was delivered; saving and reopening an order gives
  back each line's note and special price; the order grid can show or
  hide the Notes and Special Price columns from the Columns menu;
  products can be filtered by notes, special price and regular price. How a special price changes a line's total is not
  yet known (issues/check-the-port-against-a-5-12-8-database.md).

## AVF-125: Options has a title for each points box and the representative's state, zip and country

- Priority: should
- Why: 5.12.8 let a representative name the nine points boxes, and split
  the state, zip and country out of one address line.
- Accept: Options holds a title of up to 20 characters for each of the
  nine points boxes, starting as "Points 1" to "Points 9"; the
  representative's state (50), zip (10) and country (2), starting
  empty; and a baseline price update choice starting as N.

## AVF-126: An older database is brought to layout 18 the way 5.12.8 did it

- Priority: must
- Why: A customer's file may have been last opened by an older release.
  5.12.8 changed its data in set ways when it upgraded it, and the port
  has to end up with the same data.
- Accept: importing a database does each of 5.12.8's steps that belongs
  to a layout above the file's own. 13: an order is delivered where its
  payment-delivered mark was set and not delivered where it was clear. 14:
  an order that still has neither is delivered, which is every order of a
  layout 13 file, and the person is told. 15: an order counts as printed
  on the order summary, on all its rows, when any of its items did. 16:
  every product's stock on hand moves into an inventory row (catalog
  number, description, shade, size, last price, quantity) and the
  product's own becomes 0. 17: every customer gets gender F and language
  English. 18: every customer gets the picture "NO Picture", each row's
  back order message is copied into its original back order message, and
  Options gets the starting values of AVF-125.

## AVF-127: Inventory can be kept, sold from and reported

- Priority: must
- Why: The Inventory window and its reports are what 5.12.8 added for
  representatives who keep stock.
- Accept: the Inventory window finds an item by catalog number and adds,
  changes or deletes it, with the original's messages; category and
  storage location offer the values already used; a row may have a
  quantity in stock or a quantity sold, not both; the window filters by
  In Stock, Sold and By Product; an order line sold from stock takes its
  quantity out of inventory through "Adjust Quantity In Stock", and an
  order with such a line warns that deleting it does not put the stock
  back; reports 8A to 8D print stock on hand and stock sold, each long
  and short; Utilities can delete all inventory.

## AVF-128: An invoice prints in the customer's language

- Priority: should
- Why: The point of the translations: a Spanish- or French-speaking
  customer gets an invoice they can read.
- Accept: an invoice for a customer whose language is Spanish, French
  or Custom prints each of the 55 worded items from that language's
  rows, using the male wording for a man where one exists, and dates in that language's date format; an English
  customer's invoice is unchanged; Options has a Language tab where the
  words of each language can be changed.

## AVF-129: The invoice can carry a watermark and an image

- Priority: could
- Why: 5.12.8 let a representative put a picture behind the invoice or
  on it.
- Accept: the invoice report has a Watermark Graphic tab and an Image
  tab, each with a picture file (jpg or gif), an alignment and a size
  mode; the picture prints as set.

## AVF-130: Delivered and deposited are marked per order and per payment

- Priority: should
- Why: 5.12.8 moved the delivered mark onto the order and added batch
  tools for both marks, which representatives use at delivery time.
- Accept: an order is marked delivered or not, and the Customers screen
  shows the marks of up to ten orders ("Delivered By Order (Max 10)");
  Utilities can mark every order of a campaign delivered or not
  delivered, mark payments deposited, pay in full every order of the
  campaign that has no payment, and delete a campaign's payments after
  asking; the Customers screen has Apply Previous Balance, Clear & Pay
  In Full and Pay Another Campaign In Full; when an earlier credit is
  larger than the campaign's orders a REFUND payment is made, with the
  original's message.

## AVF-131: The main window has the two buttons and the backup choice of 5.12.8

- Priority: must
- Why: The main window is the first thing a customer sees, and theirs
  is 5.12.8's.
- Accept: the main window has ten buttons (Customers, Reports, Options,
  Products, Expenses, Utilities, Histories, Web Submission, Inventory,
  Exit) with the original's help lines; a Backup Options box with None,
  Manual and Auto in place of the "Backup DB on Exit" tick box; and a
  Misc menu of Print Screen, Reset Screen Size / Position, Reset All
  Screens Sizes / Positions and Reset All Grids. Where this differs
  from AVF-100, this wins. Web Submission opens the order summary only
  (sending to the company's web site is left out of the port).

## AVF-132: Every grid's layout can be saved and reset

- Priority: should
- Why: 5.12.8 added Save Grid Layout and Reset Grid Layout to every
  window with a grid, and Reset Screen Size / Position to every window.
- Accept: each window listed in docs/legacy/menus-5-12-8.md has the
  Save and Reset Grid Layout items named there, one pair per grid, and
  Reset Screen Size / Position; a saved layout (column order, widths
  and hidden columns) comes back the next time the window opens.

## AVF-133: Product, shade and size can be 255 characters

- Priority: should
- Why: 5.12.8 raised the limit from 30 so long product names are not
  cut. This replaces the 30-character limit of AVF-097 for these six
  fields.
- Accept: an order line's product, shade and size and a product's
  description, shade and size each keep up to 255 characters; text past
  the limit is not accepted.

## AVF-134: A backup can be a .AV4BK file

- Priority: should
- Why: 5.12.8 writes and opens backups with this file type, and
  customers have them.
- Accept: the open and restore dialogs list `.AV4BK`, `.AV4DB`, `.MDB`
  and `.AV4WK` files, and a `.AV4BK` backup from the original can be
  imported like a `.AV4DB`.

## AVF-135: More reports, labels and summaries of 5.12.8 are there

- Priority: should
- Why: Beyond inventory, 5.12.8 added to the report list.
- Accept: the report list has label size E (29.7 mm x 52.5 mm on A4, 4
  across, 10 down, 4 lines), and payment summaries by type, by
  customer, by helper and of balances as of a campaign; the Payment
  Summary window prints the customer's payment summary; Utilities can
  import customers from a text file of name, two address lines, city,
  state and zip code.
