# The windows and menus of 5.12.8

[The screens and reports](screens-and-reports.md) lists the windows of
the v5.8.30 source. This page is what release 5.12.8 shows instead,
read from the window descriptions inside the program
([how](layout-18.md#how-it-was-read)). The port's windows follow this
page where the two differ.

`####` is where the program puts "Campaign". An `&` comes before the
letter that is underlined.

## Main window

Ten buttons, two more than 5.8.30, each with a line of help:

| Button | Help line |
| --- | --- |
| &Customers | Search / Update Customers, Process Orders. |
| &Reports | View / Print Reports. |
| &Options | Set Current #### / Year, Set Processing Options. |
| &Products | Maintain Product Information. |
| &Expenses | Enter expenses and amounts due on invoice. |
| &Utilities | Misc. Utility Functions. |
| &Histories | Search Order History. |
| **&Web Submission** (new) | Order Summary / Web Submission. |
| **&Inventory** (new) | Maintain Inventory. |
| E&xit | Exit Customer Management System, Remember to keep current backups. |

Also on the window: "&Next ####" and "&Previous ####" (help line "Change
Current ####. See Title Bar For Current #### Setting."), a
"<== Your Name ?" button, "Registered To:", "Todays Date / Time", "Main
Menu", and the "&Compact DB on Exit" tick box.

**Changed:** the "&Backup DB on Exit" tick box is gone. In its place is
a box titled "Backup Options" with three choices: None, Manual, Auto.
The window also reports "Auto Open:" and "Backup Destination:".

Menus:

- **&File:** &New Database, &Open Existing Database, &Close Database,
  &Backup Database, &Restore Backup, &Repair Database, &Compact Database,
  a line, E&xit, a line, Last Used 1 to Last Used 10, a line, Upload File
  or Database, Download File, a line, &Import Product Database. The same
  as 5.8.30.
- **&Misc:** &Print Screen, &Reset Screen Size / Positon (the original's <!-- spellchecker:disable-line -->
  spelling), a line, &Reset All Screens Sizes / Positions, &Reset All
  Grids. **Changed:** 5.8.30 had Print Screen, Reset All Screens Sizes to
  Defaults, Reset All Report Fonts to Defaults, Reset All Grids to
  Defaults.
- **&Help:** &Help, &About, &Order This Software.
- **&Register:** Enter Registration Code.

## On every window

Every window's Misc menu gained **&Reset Screen Size / Position**. Every
window with a grid gained **&Save Grid Layout** and **&Reset Grid
Layout** (5.8.30 had these only on the order window, under longer
names). Where a window has more than one grid, each has its own pair:

| Window | Grid layout items |
| --- | --- |
| Customers | Save and Reset Payment Grid Layout, Save and Reset Dates Grid Layout, in a new &Misc menu |
| Options | Save and Reset Earnings Grid Layout |
| Totals | Save and Reset Grid Layout Tab-1 to Tab-4 |
| Utilities | Save and Reset Payments Tab-1 and Tab-2 Grid Layout |

## Order entry

- **&File:** &Save Order / Exit, &Print / Save Order, &Print Preview
  (eMail) / Save Order, &Cancel Changes, &Delete Order, &Mark Current Row
  Back Ordered, &Mark Current Row Unavailable, &Mark Current Row
  Substituted. Unchanged.
- **&Columns:** &Hide Tax 1, &Hide Tax 2, &Hide Order Quantity, &Hide
  Price Quantity, &Hide Discount, &Hide Total, &Hide BackOrder, &Hide
  Earnings, &Hide Campaign #, &Hide Reg Price, **&Hide Notes** (new),
  **&Hide Sale Price** (new). When a column is hidden its item reads
  "&Show ..."; the special price's reads "&Show Special Price" and
  "&Hide Special Price" once the window is open.
- **&Misc:** &Single Lines, &Multiple Lines, a line, &Save Grid Layout,
  &Reset Grid Layout, &Reset Screen Size / Position, a line, &Print
  Screen, a line, &Check Histories (All), &Check Histories (Current
  Customer).
- **&Help**, as on the main window without Register.

New on the window: an "Add On Order" tick box, and "Adjust Quantity In
Stock" for a line sold from inventory (the program's own advice: enter
stock items and catalog items as separate lines; the stock line has 99
where the campaign ordered from goes).

## Customers

Menus as in 5.8.30, with "&Customer Order Summary (Complete)" renamed
**&Customer Order Summary**, and the new &Misc menu above.

New on the window: gender, language and a picture ("Select Customer
Picture", "No Picture"); links to Yahoo Maps, Google Maps and Mapquest;
and in the payments area "Apply Previous Balance", "Clear & Pay In
Full", "Pay Another #### In Full", "Payment Details" and "Delivered By
Order (Max 10)".

## Products

- **&Data Entry:** &Show Current ####, &Show BaseLine ####, &Data Entry
  Current ####, &Data Entry BaseLine ####. **Changed:** the two BaseLine
  items lost "(Inventory)" from their names.
- **&Filter:** &By #### Year, &By #### Number, &By Product Number, &By
  Earnings Level, &By Page, &By Description, &By Shade Fragrance, &By
  Size, **&By Notes** (new), &By Tax 1, &By Tax 2, &By Unit Price, **&By
  Special Price** (new), **&By Regular Price** (new), &By #### Year and
  Number. **Gone:** &By Quantity on Hand; stock is now in Inventory.
- **&Misc:** &Copy Products To Next ####, &Print Screen, and the grid
  and screen items.

## Inventory (new window)

- **&File:** E&xit.
- **&Misc:** &Print Inventory Report, &Print Preview Inventory Report,
  &Print Screen, &Save Grid Layout, &Reset Grid Layout, &Reset Screen
  Size / Position.
- **&Filter:** &In Stock, &Sold, &By Product, &Clear Filter.
- **&Help.**

The window finds an item by catalog number, then adds, updates or
deletes it. Its messages: "Ready for Add", "Ready for Update or Delete",
"Not found, Use Add to enter a new inventory item.", "More than 1 row
found. Please use grid to edit.", "Please enter a number in Quantity",
"Please enter a valid price.", "When updating Quantity In Stock or
Quantity Sold, One of the quantities must be zero.", "No Inventory
Found." Category and storage location are drop-down lists of the values
already used; "sold to" is a list of the active customers' names.

## Web Submission (new window)

Replaces the 5.8.30 "Submit order" window.

- **&File:** &Print, &View, a line, E&xit.
- **&Misc:** &Print Screen, &Reset all Options / Check Boxes to
  defaults, &Reset Screen Size / Position.
- **&Help.**

The port leaves out sending an order to the company's web site
([screens and reports](screens-and-reports.md#left-out-of-the-port));
the order summary this window prints stays.

## Payment Summary

**&Misc:** &Print Customer Payment Summary, &Print Preview Customer
Payment Summary (5.8.30 said "Order Summary" in both), &Print Screen,
and the grid and screen items.

## Options

Eight tabs: General, Printing (1), Printing (2), Invoice Messages,
Taxes, Global Messages, Report Email, **Language** (new:
[the invoice in other languages](translations.md)). Also new: a title
for each of the nine points boxes, and the representative's state, zip
and country.

## Reports

New in the report list:

- 7. Labels Size E (29.7mm x 52.5mm - A4): 4 across, 10 down, 4 lines.
- 8A. Inventory - In Stock, 8B. Inventory - Sold, 8C. Inventory - In
  Stock - Short, 8D. Inventory - Sold - Short.
- Payment summaries by type, by customer, by helper and of balances
  (tabs "&1. Payments" and "&2. Balances", "As Of #### Year / Number").

The order (invoice) report's tabs are &Campaign, &Options, &Customer,
&Selection, **&Watermark Graphic** and **&Image**: a picture behind the
invoice or on it, each with a file, an alignment (Top Left, Top Right,
Bottom Left, Bottom Right and others) and a size mode (Stretch and
others). Customers' phone numbers print on more reports, and a label's
last line can read "Postal Code - City - State".

## Utilities

The payments page has two tabs, "&1. Existing Payments" and "&2. Orders
Without Payments", with: mark all orders delivered or not delivered,
mark all deposited, apply full payment to every order of the campaign
that has no payment, and delete all payments for the campaign. Its grid
has tick columns for deposited and delivered. Also new:
"Delete ALL Inventory", and a customer import from a text file, one
customer a line as Name, Address 1, Address 2, City, State, Zip Code.
