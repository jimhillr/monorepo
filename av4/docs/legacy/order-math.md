# How an order adds up

The rules in `gSaveOrderRS` (`AV4_Orders.bas`, v5.8.30) and in Jim's note
`Order Calc Logic.rtf`, as ported in
[`core/src/order/build.rs`](../../core/src/order/build.rs). The tests in
`core/tests/order_totals.rs` and `order_rows.rs` check each rule.

## An order is a run of rows

An order is saved as rows in one table, in this order. The flag is what
tells the rows apart.

| Flag | Row | When |
| --- | --- | --- |
| `DETAIL` | One per item | Always. A blank grid line is skipped |
| `LINE` | Thirty dashes | Always |
| `SUBTOTAL` | `**  Sub Total` | Always |
| `LDISCOUNT2` | `**  Line Item Discounts` | Any line has its own discount |
| `DISCOUNT` | `**  Special Discount 10%` | A whole-order discount applies and is not 0 |
| `CHARGE` | `**  Processing Charge` | See step 4 |
| `TAX` | `**  TAX1  8.25%` | See step 5 |
| `TAX2` | `**  TAX2  2%` | See step 6 |
| `SPECIALCHG` | `**  ` and the words typed | A special charge or credit was typed |
| `FLATCHG` | `**  Surcharge Amount` | Options has a flat amount and the order's switch is on |
| `FLATCHG` | `**  Surcharge Percent 2%` | Options has a flat percent and the order's switch is on |
| `HELPERDISC` | `**  Helper Discount - `, with the earnings type's name beside it | One per earnings type, when the customer is a business helper who gets it on the invoice. See [below](#a-business-helpers-discount) |
| `OPTIONS` | (no words) | Always. Remembers the order's five switches and its one-time discount |
| `TOTAL` | `**  Grand Total` | Always |
| `SAVINGS` | `**  Total Savings $4.00` | Options shows savings and there are some |

The discount and tax labels are cut at 30 characters, as the old routine
cut them. It did not cut the special charge label or the two surcharge
labels, so those are held only to the 255 characters the field holds in
the [last releases](newer-release.md); a percent surcharge with a
twenty-character name and a percent with decimals passes 30. An item's
own text is cut at what the old database's fields held: page 8, catalog
number 10, a message 50, and product, shade and size 255 (30 until the
last releases widened them) (AVF-097).

## The steps

1. **Each line.** Line total = price quantity x unit price, to the cent.
   The price quantity can differ from the quantity delivered ("3 for the
   price of 2").
2. **Line discount.** A line with its own discount percent gets
   line total x percent / 100 taken off, to the cent, and the words
   `(Discount 10% for $-1.50)`. A half cent here does not always go to
   the even cent; see [Rounding](#rounding).
3. **Whole-order discount.** The percent is the one typed for this order
   only or, if that is 0, the customer's standing discount. It is taken on
   the subtotal less the lines that had their own discount. The order's
   Discount switch turns it off.
4. **Processing charge.** The amount in Options is added when all of these
   hold: it is over 0, the order's Charge switch is on, the subtotal is
   not 0, and the customer is marked as paying it. If every item is back
   ordered, unavailable or already processed, the program asks whether to
   leave the charge off.
5. **Tax 1.** Rate: the customer's own if set, else the one in Options.
   Charged on the lines ticked for tax 1, plus the processing charge if
   Options says to tax it, less all discounts if Options says tax comes
   after discounts. The Tax switch turns both taxes off.
6. **Tax 2.** The same with its own rate and its own ticks, and
   optionally charged on the tax 1 amount as well.
7. **Special charge, flat amount, flat percent.** Added as they are; the
   flat percent is taken on the subtotal.
8. **Grand total.** The subtotal plus every row after it.

## A business helper's discount

A helper is a customer who brings in other customers' orders and earns a
percent of them, set per earnings type on the helper's record. When that
record has "This Customer is a Helper" and "Show as Discount on Helper
Invoice" ticked, every order saved for the helper gets discount rows,
after the surcharges and before the switches row
([`core/src/order/helper.rs`](../../core/src/order/helper.rs), tests in
`core/tests/helper_discounts.rs`).

- **What counts.** Every item row saved in the order's campaign whose
  business helper number is this customer, whoever's order it is on. A
  helper assigned to themself earns on their own items too, the order
  being saved included.
- **The sum.** For each earnings type: line total x the helper's percent
  for that type / 100, added up over those items. With "use discounted
  total" ticked, each line total first has its discount taken off (its
  own line discount, or its share of the whole-order discount).
- **The row.** A type whose sum is 0 gets no row. Otherwise the sum is
  rounded to the cent once, a half cent going to the even cent, and
  written as a minus, with the earnings type's name (cut at 30
  characters) in the shade column. A sum under half a cent still gets a
  row, of 0.00. Returns can turn the row into a charge.
- **The grand total** has the rows taken off.
- **Order of the rows.** By the earnings type's name, then its code,
  whatever the case. The original did not ask for an order; this is the
  order its database gave back for that statement.
- **Only at save.** The rows show what was saved in the campaign at that
  moment. An order the helper saved earlier is not caught up, which is
  why the Customers screen said "The parent helper order must be SAVED
  after all child orders are entered." The order that back ordered items
  are added to is saved the same way, so it gets the rows for its own
  campaign.

Example: the helper earns 10% on Regular Items and 5% on Fixed. Their
customers' orders in the campaign hold 28.25 of Regular Items and 20.00
of Fixed. The helper's 10.00 order is saved with
`Helper Discount - Fixed` -1.00 and `Helper Discount - Regular Items`
-2.82 (2.825, half a cent to the even cent), and a grand total of 6.18.

None of the old databases read for this (about 130 that hold orders)
has a saved helper discount row, so these rules come from the original's
code alone and were not checked against saved orders.
)
Back orders, when the order is processed (any line flagged B, U or S):

- An item flagged **B** stays on this order with the words
  `** Back Ordered ** 2@4.99` and with its quantity, price, discount and
  total all set to 0, so saving the order again cannot charge it again.
  A copy at full price, flagged P and with no message, joins the
  customer's highest-numbered order in the campaign chosen, or starts
  order 1 there. That order is deleted and saved again from all its
  items, sorted by the print sequence option, with its own switches,
  one-time discount and special charge, under the lowest unused number.
  It is dated today and its delivered tick is cleared (`gAddBackOrders`).
- **U** stays with `** Unavailable **` and the same zeros.
- **S** keeps its cost and gets `** Substitution **`.
- A message typed on a line is kept only when the line is already
  flagged P.

Every saved row also carries when it was saved, whether the order is
marked summarized and whether it prints on the invoice (every row but the
switches row); item rows carry the customer's business helper number.

## Rounding

Three habits of Visual Basic decide the last cent, and the port keeps all
three.

- `Round(x, 2)` sends a half cent to the **even** cent: 2.5 cents is 2,
  3.5 cents is 4.
- Tax and the flat percent pass through a `Currency` variable, which holds
  four decimals, before being rounded to the cent. So the amount is
  rounded twice. Mostly that changes nothing. It matters when the exact
  amount is a hair off a half cent: 8.25% of 123.94 is 1022.505 cents,
  the four-decimal step makes that 10.2250, and the half cent then goes
  to the even cent: 10.22, where rounding once would give 10.23.
- A line discount (`Round(total * percent / 100, 2)`) is worked out as a
  binary number, a `Double`, which cannot hold most cents exactly. Half
  of 17.99 is 8.995 on paper, but in binary the sum comes out a hair
  under 899.5 cents, so the discount is 8.99 where the even cent would
  be 9.00. Half of 8.21 comes out a hair over and gives 4.11, not 4.10.
  When the binary sum is exactly half a cent (half of 5.99), it goes to
  the even cent. An item's share of a whole-order discount is rounded
  the same way. The whole-order discount row itself is not: it passes
  through four decimals like tax.

## Checked against saved orders

Every rule above was checked by rebuilding orders the old program saved,
from their item rows, and comparing each total row to the cent. The
databases are the test and support copies in the two archives. They were
read in place, and only the counts below were kept
([what stays out](what-stays-out.md)).

There are 112 different databases holding 43,069 different orders. None
was saved by v5.8.30 itself; the newest were saved by the releases just
before it, which already kept all five switches with the order and worked a line
discount out with the same expression.

**The 7,297 orders saved with five switches.** All but 8 rebuild to the
same cents on every total row.

| Row | Saved | Same |
| --- | --- | --- |
| Lines' own discounts (each line) | 6,705 | 6,705 |
| of those, half a cent on paper | 882 | 882 |
| Special Discount | 536 | 536 |
| of those, half a cent on paper | 40 | 40 |
| Processing Charge | 6,173 | 6,173 |
| Special charge or credit | 46 | 46 |
| Surcharges | 5 | 5 |
| Tax 1, with the tax options the database has now | 6,805 | 5,916 |
| Tax 2, likewise | 1,352 | 1,348 |
| Grand Total, likewise | 7,297 | 6,405 |
| Grand Total, with some setting of the tax options | 7,297 | 7,289 |

A saved order does not record three option settings its tax depends on
(tax the processing charge, tax after discounts, tax 2 on tax 1), and a
representative can change them later. So 884 orders match only with other
settings than their database has today. Of the 8 that match with none,
4 have item rows that do not add up to their own saved subtotal and 4
have a tax row that no setting explains; none is within a few cents, so
none is a rounding difference.

The line discounts are what this check corrected. The port first rounded
the exact decimal amount to the even cent, which gave the saved amount on
815 of the 882 half-cent lines. The binary sum gives it on all 882.

**The 35,772 orders saved by older releases** (three switches or none).
35,045 rebuild to the same cents with some setting of the tax options;
727 do not. Those releases had rules v5.8.30 no longer has: a line total
that is not the priced quantity times the price (454 orders), a grand
total one cent off the sum of its rows (102), tax (136) and discounts
(35) worked out another way. The port follows v5.8.30, so these stay as
they are. It matters for [importing](../../issues/import-a-legacy-database.md):
an imported order must keep its saved rows and not be worked out again.

The tax rule's two roundings were checked first, on the orders with a tax
row and no discounts: the two-step rule gave the saved tax in every case
where the rules disagree and the order had no processing charge (8 of 8;
rounding once got 7, rounding half up got none).

No saved label or message in any of these databases uses another
country's number format (50,316 discount messages and 69,882 tax
messages, all with a point for the decimals), so the port writes amounts
the US way everywhere; see the differences below.

## A worked example

Customer discount 5%, processing charge 0.75, tax 1 at 7.5% (not after
discounts), a flat amount of 1.00 and a flat percent of 2%.

| Item | Qty | Price | Line total | Notes |
| --- | --- | --- | --- | --- |
| Hand Cream | 2 | 12.99 | 25.98 | 10% line discount |
| Perfume | 1 | 40.00 | 40.00 | |
| Gift Card | 3 | 4.50 | 13.50 | Not taxed |

| Row | Sum | Amount |
| --- | --- | --- |
| Sub Total | 25.98 + 40.00 + 13.50 | 79.48 |
| Line Item Discounts | 10% of 25.98 = 2.598 | -2.60 |
| Special Discount 5% | 5% of (79.48 - 25.98) = 2.675, half cent to even | -2.68 |
| Processing Charge | | 0.75 |
| TAX1 7.5% | 7.5% of (25.98 + 40.00) = 4.9485 | 4.95 |
| Shipping (typed) | | 3.00 |
| Surcharge Amount | | 1.00 |
| Surcharge Percent 2% | 2% of 79.48 = 1.5896 | 1.59 |
| **Grand Total** | | **85.49** |

## Differences from the old program, on purpose

- **The "only back orders" question** is asked by the screen and passed
  in as an answer, so the sums can be tested without a screen.
- **Deleting a customer also deletes their payments.** The old program
  left them, and the next new customer, who is given the freed number,
  inherited them.
- **Amounts are always written the US way.** The old program asked
  Windows how to write money, so on a computer set up for another country
  a saved label could read differently. The port always writes "1,234.50",
  and a negative amount of savings as "($0.75)". No saved order found
  was written any other way.
- **Text longer than a field is cut.** The old program's boxes stopped at
  the field's length, and its database refused longer text. The port's
  rules cut it at the field's length instead.
- **Card details are stored only encrypted** (AVF-009), where the old
  program stored them as typed. Jim chose this, and the delete above,
  on 2026-12-24. Everything else follows the original.
