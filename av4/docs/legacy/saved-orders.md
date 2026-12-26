# Opening, changing, copying and deleting an order

What the original did between a saved order and the order grid, read
from `Av4_Order.frm` of v5.8.30 (`Form_Activate`, `Ms_Init_Work_Orders`,
`Ms_Warning`, `Ms_Save`, `Ms_Delete`, `Cmd_Copy_Order_Click`,
`mLoadBackCopyOrders`). The port is `av4_core::order` (`open`, `change`,
`delete`, `copy_items` and the small rules beside them); the tests are
`core/tests/order_change.rs`. How the saved rows are worked out is in
[How an order adds up](order-math.md).

## Opening (AVF-056)

- Only item rows go to the grid, in saved order. The grid's total price
  of a line is its saved line total less its line discount, cut to the
  cent.
- The switches row gives back the five tick boxes (a letter that is not
  N counts as ticked), the "this order only" discount percent and the
  dates the order was entered and last changed.
- The special charge row gives back the charge's amount and its words
  (the label without its first four characters). With no such row the
  words start as the Options text and the amount as 0.
- "Set Order as Summarized" follows the last item row.
- The status bar reads `Total: $ 71.87 (Not including Taxes, Discounts,
  Processing/Special Charges)`.
- A new order, or an order number with no rows, starts with every box
  ticked and nothing else set.

The v5.8.30 order screen had no delivered box and saved every order as
delivered. The port hands back what was saved.

## The warning line

`Check:  Comments/Special Chg/Proc. Chg/Discount/Tax/Flat Amount/Flat Percent`,
with two spaces after the colon, always in that order, and empty when
nothing applies:

| Word | Shown when |
| --- | --- |
| Comments | the customer has any order comment |
| Special Chg | the order has a special charge row |
| Proc. Chg | the processing charge box is not ticked |
| Discount | the customer has a standing discount, ticked or not |
| Tax | the tax box is not ticked |
| Flat Amount | the flat amount box is not ticked |
| Flat Percent | the flat percent box is not ticked |

## Changing (AVF-053, AVF-054)

A save always works the same way, for a new order and an opened one:

1. Back orders are processed when any line is flagged B, S or U (not
   P). The campaign for back orders must then be later than the current
   one, or the save stops with "Back Order Campaign Year/Number must
   Greater than the Current Campaign Year/Number.  See the Backorder
   Option Tab to adjust campaign." and nothing is touched.
2. The order that was opened is deleted (a new order deletes nothing).
3. The grid is sorted by the print sequence option and saved as a new
   order under the customer's lowest unused number in the current
   campaign, with the order date from the screen. That number can be
   the one just freed, or a lower one.

Payments are kept in their own table under the order number they were
taken against, so they stay where they were.

The campaign for back orders starts as the next campaign; past the
"last campaign number of the year" option it is campaign 1 of the next
year.

## Deleting (AVF-053)

After "Do you wish to DELETE this Order?" the order's rows are deleted.
Its payments stay.

## Copying (AVF-059)

The copy tab lists the customer's order numbers in a chosen campaign,
starting at the campaign before the current one (before campaign 1:
campaign 30 of the year before, or campaign 1 of the oldest year with
orders when that is later). Copying adds the source order's item rows
to the grid, each with its "campaign it is from" set to the current
campaign number. Nothing else comes over: no switches, discount or
special charge. The original then says "n Order details copied." (or
"No order found.") and asks whether to delete the source order.

## Differences from the old program, on purpose

- The delete and the save of a changed order are one database step: if
  the save fails, the old order is still there. The original deleted
  first and could lose the order.
