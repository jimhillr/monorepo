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
| `HELPERDISC` | `**  Helper Discount - ` | The customer is a business helper who gets it on the invoice. Not ported yet |
| `OPTIONS` | (no words) | Always. Remembers the order's five switches and its one-time discount |
| `TOTAL` | `**  Grand Total` | Always |
| `SAVINGS` | `**  Total Savings $4.00` | Options shows savings and there are some |

Labels are cut at 30 characters.

## The steps

1. **Each line.** Line total = price quantity x unit price, to the cent.
   The price quantity can differ from the quantity delivered ("3 for the
   price of 2").
2. **Line discount.** A line with its own discount percent gets
   line total x percent / 100 taken off, to the cent, and the words
   `(Discount 10% for $-1.50)`.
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

Two habits of Visual Basic decide the last cent, and the port keeps both.

- `Round(x, 2)` sends a half cent to the **even** cent: 2.5 cents is 2,
  3.5 cents is 4.
- Tax and the flat percent pass through a `Currency` variable, which holds
  four decimals, before being rounded to the cent. So the amount is
  rounded twice. Mostly that changes nothing. It matters when the exact
  amount is a hair off a half cent: 8.25% of 123.94 is 1022.505 cents,
  the four-decimal step makes that 10.2250, and the half cent then goes
  to the even cent: 10.22, where rounding once would give 10.23.

This was checked against orders the old program saved. In about 16,700
saved orders with a tax row and no discounts, the two-step rule gave the
saved tax in every one of the cases where the rules disagree and the order
had no processing charge (8 of 8; rounding once got 7, rounding half up
got none), and it was the best fit among orders with a taxed charge
(371 of 424; rounding once 361, half up 12). The rest of those depend on
option settings the saved order does not record. The databases were read
in place and only these counts were kept.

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
- **Card details are stored only encrypted** (AVF-009), where the old
  program stored them as typed. Jim chose this, and the delete above,
  on 2026-12-24. Everything else follows the original.
