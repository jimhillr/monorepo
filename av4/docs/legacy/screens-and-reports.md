# The screens and reports

What the port has to look and work like. The help pages (`HLP/` in
`Archive.zip`) show each screen; this page is the list.

## Main window

Title bar: `AV4  (Campaign 5 For 2007) - Version 5.8.30 Registered`.

Eight large buttons: **Customers, Reports, Options, Products, Expenses,
Utilities, Histories, Exit**. "Next" and "Previous" buttons step the
current campaign, between 1 and 30. Two tick boxes: "Compact DB on Exit"
and "Backup DB on Exit". The window also shows who the copy is
registered to and today's date and time.

Menus, with the old wording:

- **File:** New Database, Open Existing Database, Close Database, Backup
  Database, Restore Backup, Repair Database, Compact Database, Exit, the
  last ten databases used, Upload File or Database, Download File,
  Import Product Database.
- **Misc:** Print Screen, Reset All Screens Sizes to Defaults, Reset All
  Report Fonts to Defaults, Reset All Grids to Defaults.
- **Help:** Help, About, Order This Software.
- **Register:** Enter Registration Code.

## Screens

| Screen | What the representative does there |
| --- | --- |
| Customers | Finds a customer; edits names, addresses, phones, email, status (Active, Closed, Deleted), discount, own tax rates, brochure count, delivery notes; keeps notes and dates to remember; opens their orders |
| Order entry | Types an order line by line (page, catalog number, product, shade, size, quantity, price), with product lookup from the campaign's catalog and the last few campaigns; sets line discounts, a discount for this order, a special charge; marks items back ordered, unavailable or substituted; takes payments; prints the invoice |
| Products | Keeps each campaign's catalog: prices, regular prices, taxable or not, earnings type, stock on hand |
| Reports | Picks one of twenty reports, its filters, sort order and fonts; previews, prints, exports or emails it |
| Options | Representative's details, current campaign and year, tax names and rates, processing charge, surcharges, invoice messages and print options, earnings levels |
| Expenses | Business expenses per campaign, and mileage |
| Totals | A campaign's sales, the amount due to the company, and earnings |
| Utilities | Import a product file, update prices, process shorts, delete old campaigns, repair and compact the database |
| Histories | A customer's past orders; a product's past sales |
| Search | Finds customers, orders or products by any field |
| Submit order | Sends the campaign's combined order to the company's web site |

## The look

Standard Windows 95-era controls: a gray dialog background, sunken white
text boxes, raised buttons, tabs, data grids with a fixed gray header row,
8-point MS Sans Serif text. Windows can be resized and remember their size.
The port aims for the same layout, wording and order of fields with
today's controls, not a pixel copy.

## Reports

The twenty reports and their forty layouts are listed in
[source files](source-files.md#reports). Each can be previewed, printed,
and exported or emailed as PDF, Excel, RTF, HTML, text or TIFF.

## Left out of the port

- **Submit order by web macro, FTP upload and download.** The web sites
  and server they talked to are gone.
- **Palm handheld sync.**
