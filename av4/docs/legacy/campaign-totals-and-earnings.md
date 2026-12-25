# Campaign totals and earnings

What the original worked out for a campaign: what was sold, what the
representative earned on it, and what was left after expenses and the
amount due to the company. The rules are in `Ms_Earnings` and
`Ms_CampaignTotals` (`Av4_ActiveReports.frm`, v5.8.30), the report
layouts `rptEarnings` and `rptCampaignTotals`, and the Totals Due grid of
`Av4_Totals.frm`. They are ported in
[`core/src/earnings.rs`](../../core/src/earnings.rs) and
[`core/src/totals.rs`](../../core/src/totals.rs), and
`core/tests/earnings.rs` and `campaign_totals.rs` check each rule with
made-up orders (AVF-091).

## Earnings

Every item on an order carries an earnings type, a letter or digit. A new
database has two: F, "Fixed", and R, "Regular Items". Options keeps each
type's name, whether it is included in the sales total, and up to fifteen
levels, each a sales amount with the percent earned up to it.

The Earnings report is asked for a campaign and a year (either can be
"All"), with or without returns, and for all customers, those with no
business helper, those with one, or one helper's customers.

1. **Which lines count.** Item rows (`DETAIL`) of the chosen campaign,
   year and customers, except those whose back order flag is P. With
   "Include Returns" unticked, only lines whose total is over 0.
2. **The sales total.** The totals of those lines whose earnings type is
   marked "include in sales total", added together. With no such lines it
   is 0.
3. **A line per type.** The lines are added up by earnings type, whether
   or not the type is in the sales total, and listed in type order.
4. **The percent.** The sales total, not the type's own sales, is looked
   up in the type's table: the percent is that of the first level the
   sales total is less than or equal to. A total over every level earns
   0. A type that items carry but Options no longer has is listed as
   "Missing Description" and earns 0.
5. **The earnings.** The percent of the type's sales, to the cent. The
   original wrote `Round((percent / 100) * sales, 2)`, which Visual Basic
   works out as a binary number, so an amount that is exactly a half cent
   on paper can round either way: 35% of 123.30 is 43.155 and comes out
   43.15, and 45% of 12.30 is 5.535 and comes out 5.54. The port does the
   sum the same way and gives the same cent.
6. **The last line** adds every type's sales and every type's earnings,
   and under it the report says "The Unit Total of all orders is
   $1,234.50. This amount was used to retrieve the correct percentage for
   each Earnings Type."

### A worked example

Made-up sales in one campaign, with the two starting types and a third,
X, that is not in the sales total and pays 10% up to 100.00 and 15% up to
200.00:

| Type | Sales | In the sales total | Percent at 150.00 | Earnings |
| --- | --- | --- | --- | --- |
| F Fixed | 50.00 | Yes | 20 | 10.00 |
| R Regular Items | 100.00 | Yes | 30 | 30.00 |
| X | 30.00 | No | 15 | 4.50 |
| **Total** | **180.00** | 150.00 | | **44.50** |

Regular Items pays 30% because 150.00 is over its 134.99 level and within
its 269.99 level.

## The amount due to the company

The totals table has one row for each of a year's thirty campaigns, made
when the year is first used. Its one figure is the amount due to the
company for that campaign. The original never worked it out: the
representative types it into the Totals Due grid of the Totals screen,
which lists the current year's campaigns in order. Something typed that
is not a number is refused with a beep.

## The Campaign Totals report

One line for each campaign of a year that has a totals row, in campaign
order, then a line adding the year up. Orders marked as supplies are left
out of every column.

| Column | What is added up |
| --- | --- |
| Campaign Number | |
| Order Count | The campaign's orders (their `TOTAL` rows) |
| Sub Total | `SUBTOTAL` rows |
| Order Discounts | `DISCOUNT` rows |
| Line Item Discounts | `LDISCOUNT2` rows |
| Processing Charge | `CHARGE` rows |
| Special Charge | `SPECIALCHG` and `FLATCHG` rows |
| Tax 1 | `TAX` rows |
| Tax 2 | `TAX2` rows |
| Order Total | `TOTAL` rows |
| Expenses | The campaign's expenses marked "Include Expense on Campaign Totals Report" |
| Total Due | The amount due to the company |
| Profit | Order Total less Expenses less Total Due |

[How an order adds up](order-math.md) says what each kind of row is.

## Kept from the old program

Nothing here differs from the original on purpose. Two habits of the old
program are easy to miss and are kept:

- **Binary rounding of earnings**, as in step 5 above.
- **Capital and small letters.** The old database compared text without
  regard to case, so an earnings type typed as "r" matched "R". The port
  does the same for earnings types and row flags.

The reports themselves (the page, its headings and its export) come with
the [reports step](../../issues/reports.md); the Totals screen comes with
the [remaining screens](../../issues/remaining-screens.md).
