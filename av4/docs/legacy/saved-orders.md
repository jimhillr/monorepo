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

Two more things happen around it, in `Ms_Save`'s order (AVF-055):

- **Before step 1** the nine points boxes are saved to the customer. So
  they are saved even when the save then stops at the back order
  campaign.
- **After step 3** each grid line, as it was typed, updates the
  [product list](products.md). A line with a back order flag is skipped.

A grid line remembers a little about how its product was found: whether
the price came from the baseline catalog, and the price and page before a
lower price was taken. The product list uses these during the save. The
original does not keep them with the order: it writes `N` for the
baseline mark and leaves the other three fields empty, so an opened order
starts with none. The port does the same.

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

## What release 5.12.8 keeps with a line (AVF-124, AVF-130)

Release 5.12.8 saves four more things with every order row
([layout 18](layout-18.md)). There is no source for that release, so
what the port does with each is written here with how sure it is. The
tests are `core/tests/order_line_notes.rs`.

| Field | What the port does | How sure |
| --- | --- | --- |
| Note | Saved with its item row as typed, cut to the field's 255 characters, and handed back when the order is opened | The field and its length are read from the program |
| Special price | Saved with its item row as typed and handed back. It changes no line total, tax or discount | The field is read from the program; whether it changes a sum is [not known yet](layout-18.md#not-known-yet) |
| First back order message | The save that gives a line its first message writes the same words here. A later save keeps them, whatever the message beside them becomes | The field is read from the program, and its upgrade copies the message into it. When 5.12.8 itself writes it is a guess |
| Delivered | `Y` or `N` on every row of the order, in step with the older delivered mark on the row | The upgrade sets it from the older mark. Whether 5.12.8 still writes the older mark is not known, so the port writes both |

- A back ordered line that moves to another campaign takes its note and
  special price along, and the row left behind keeps them too. The order
  it joins is saved as not delivered, as before.
- Copying an order brings each line's note and special price, since the
  copy fills the grid from the saved rows.
- A grid line holding a note or a special price and nothing else is
  still a blank line and is not saved, which is the v5.8.30 rule for a
  blank line. What 5.12.8 does with such a line is not known.
- Opening an order reads the new mark, which [the import](import.md)
  fills for a database from an older layout.

Each guess above is on the list to check against a database that
release 5.12.8 saved
([to-do](../../issues/check-the-port-against-a-5-12-8-database.md)).

## Differences from the old program, on purpose

- The delete and the save of a changed order are one database step: if
  the save fails, the old order is still there. The original deleted
  first and could lose the order.
