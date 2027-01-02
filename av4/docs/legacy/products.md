# Products, stock and the product file

How the original found a product for an order line, offered a lower
price, sold from stock, kept its product list and imported a product
file, and where each rule is in the port
([`core/src/products/`](../../core/src/products/)). Requirements AVF-055
and AVF-070 to AVF-073.

## Two kinds of catalog

Every product row belongs to a campaign's catalog (year and campaign
number). The rows under year 0, campaign 0 are the **baseline catalog**:
one row per catalog number, holding the product's regular price and the
stock on hand. A product is unique by year, campaign and catalog number.

The old database compared text without regard to capitals, so "ab-12"
finds "AB-12". The port compares catalog numbers and descriptions the
same way.

## Typing a catalog number

`Grd_Orders_BeforeColUpdate` in `Av4_Order.frm`; in the port,
`catalog_number.rs`, `lookup.rs`.

1. With the "order entry dash" option on, six digits typed without a
   dash get one: 123456 becomes 123-456. The original asked Visual
   Basic whether the six characters were a number, which says yes to
   more than digits, so 12.345 becomes 12.-345 too.
2. The number is looked for three ways at once: as typed, with every
   dash taken out, and with a dash put back in the middle of six
   characters.
3. The current campaign's catalog is looked in first, then the baseline
   catalog. A product found only in the baseline marks the line "baseline
   price used".
4. Stock on hand is added up for the number over every catalog. If there
   is any, the stock question comes next (below).
5. The line is filled in. The catalog number always becomes the
   product's own spelling, so one product is not saved twice. Page,
   description, shade and size are filled only when empty, the regular
   price only when 0. Taxes and the earnings type are taken from the
   product only when page, description, shade and size were all empty; a
   tax exempt customer's line is then untaxed. The price is filled only
   when 0, and a regular price still 0 becomes the price.
6. When the price was filled and Options asks for it, lower prices in
   past campaigns are looked for (below).

A description typed on a line with no catalog number finds a product by
its description the same way, current campaign first.

## A lower price in a past campaign

`Find_Lower_Prices` in `Av4_Order.frm`; in the port, `lower_price.rs`.

Options holds how many past campaigns to look back over, 0 to 3. Before
campaign 1 comes the last campaign of the year before, whose number is
also set in Options. For each past campaign in turn, nearest first, a
price for the same catalog number that is above 0 and below the line's
price is offered in a Yes/No question showing both.

Each campaign is compared with the line's price as it was before any
offer was taken, and a Yes does not stop the later questions: the last
Yes is the price used. The line then takes that price, its page reads
`C#nn-ppp` (campaign and page, such as `C#08-045`), it is marked as
having used a lower price, and its "from campaign" becomes the past
campaign unless the item came from stock. The price and page before the
change are kept on the line.

The same search runs when a price is typed into a line.

## Selling from stock

`Grd_Orders_BeforeColUpdate` and `Grd_Orders_BeforeDelete`; in the port,
`stock.rs`.

When the product typed has stock on hand, a box asks how many to take
from it, starting at 0. The answer is read as a number without its sign;
more than is on hand asks again; 0 or Cancel skips. For an answer above
0 the baseline product's stock becomes what was on hand less the answer,
at once and not when the order is saved, and the line becomes "from
campaign 99" with its quantity and price quantity set to the answer.

Deleting a line that took from stock asks whether to put the amount
back, and on Yes adds it to the baseline product.

## Saving an order updates the product list

`Ms_Add_To_Products` and `Ms_BaseLine_Products` in `Av4_Order.frm`; in
the port, `save.rs` and `baseline.rs`.

Each saved line with a catalog number, some description, shade or size
and no back order flag is recorded:

- A line whose "from campaign" is the current campaign adds its product
  to the current campaign's catalog, or updates it there. An existing
  product's price changes only with the "override product price" option
  on. A tax exempt customer's line never clears a product's taxes.
- Any other line (a past campaign's price, or stock) reaches only the
  baseline catalog.
- In the baseline, a product not there yet is added at the line's
  regular price. One already there keeps its prices, and takes the
  line's description, shade, size, taxes and earnings type unless it has
  stock on hand. Stock entered under any campaign for that number is
  moved onto the baseline product.

## Importing a product file

`Cmd_Import_Click` in `Av4_Utilities.frm` and `Update_Product_Baseline`
in `Av4_Load.bas`; in the port, `import.rs` and `baseline.rs`.

SierraSoft supplied each campaign's products as a product file,
`.AV4PD`: a database in the same format as the representative's own,
holding a `Products` table. It could arrive in a `.ZIP` holding that one
file. The port keeps this format, so the files customers already have
keep working.

1. The user chooses whether catalog numbers are kept with dashes or
   without. The whole product list and every saved order line are
   brought to that spelling first. When two products of one campaign
   come to the same number, the one already spelled that way stays.
2. The file is chosen. The database in use cannot be imported from, and
   a zip with more than one file is refused.
3. A file from before products had campaigns has no campaign on its
   rows: the user types a year (2000 to 2099) and a campaign (1 to 30)
   for all of them.
4. Each product in the file, except its baseline rows, goes into its
   campaign's catalog under the chosen spelling. A new one is added as
   the file has it. One already there takes the file's values and keeps
   its stock on hand.
5. The baseline catalog is brought up to date from every product the
   import touched, oldest campaign first: a product new to the baseline
   is added at its regular price; one already there takes the regular
   price when it is not 0, and the description, shade, size, taxes and
   earnings type unless it has stock on hand; stock counted under a
   campaign moves onto the baseline product.

Customers, orders (apart from the spelling of catalog numbers) and
payments are not touched.

The file is read by `av4_import::product_file`, with the reader that
[importing a legacy database](import.md) has, and the import is one
database step: if it fails, the catalog is as it was. What the file says
decides what happens:

| The file | What happens |
| --- | --- |
| Its name contains `.ZIP`, in any letter case | It is unpacked. More than one file in it: "This file contains more than 1 zipped file.  Action Cancelled." One that cannot be unpacked is tried as it is |
| Not a database | "This is not a valid database." |
| No `Products` table | "The Products table is missing." |
| No catalog number column, or a campaign year without a campaign number | "Can Not import from an Old Version of an AV4 database." |
| No campaign year column | The year and campaign typed are used for every row |
| No regular price, notes or special price column | A product already in the catalog keeps its own |
| The older Jet 3 file format, or damaged | Refused, as in [the import](import.md#what-it-accepts) |

Differences from the original, on purpose:

- A ZIP is unpacked in memory. The original unpacked it beside the ZIP,
  asked before overwriting a file there, and deleted it afterwards.
- A file from before products had campaigns is imported. In the 5.8.30
  source the query that reads the file names the campaign columns, so it
  should stop with an error
  ([to check on the demo](../../issues/check-the-port-against-a-5-12-8-database.md)).
- A row whose catalog number is empty is left out. The original's import
  stopped there with an error, half done.
- A file that unpacks to more than 256 MB is refused.

The questions and messages around the import come with the
[Utilities screen](../../issues/remaining-screens.md).

## What the port keeps on purpose

The port is an honest one: these are as the original had them, and
changing any is a to-do for after the port is in use.

- **The "use baseline price" option does nothing.** Options saves it,
  and the code that read it during lookup is commented out in v5.8.30.
  The port stores the option and ignores it too.
- **A respelled product loses its regular price.** Step 1 of the import
  rewrote each product whose number changed spelling without its regular
  price. [To-do](../../issues/regular-price-survives-a-dash-change.md).
- **Stock taken is not given back by Cancel.** The count goes down when
  the stock question is answered, whether or not the order is saved.
- **The last Yes wins** among lower price offers, even when an earlier
  offer was lower.

## Not in this step

The Products screen (editing the list, copying a campaign's products to
the next, moving stock) and the Utilities jobs beside the import (price
updates, shorts, deleting old campaigns) come with
[the remaining screens](../../issues/remaining-screens.md).
