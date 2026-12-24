# The release after the source: 5.12.8

The source the port is written from is v5.8.30 (March 2007, database
layout 13). The demo installer the original's site still offers holds a
newer program: `AV4.exe` version 5.12.0.8, built 21 January 2013. Jim has
no source for it (2026-12-24). This page lists what that program has that
the 5.8.30 source does not, read from the text inside the program (its
messages, menus and database statements), not from running it.

It is the same program grown: the same forms and modules, about 3,900 of
its messages and statements word for word in the 5.8.30 source and about
1,400 that are not.

## What 5.12.8 adds

| Area | What is new |
| --- | --- |
| Inventory | Its own table (catalog number, description, shade, size, category, price, quantity, storage location, notes, who it was sold to and in which campaign) and screen, "Adjust Quantity In Stock", and four reports: in stock and sold, each long and short |
| Orders | A note per line, a special price per line with "Show/Hide Special Price", a delivered mark on the order itself, an "Add On Order" tick with a warning, and the original back order message kept beside the current one |
| Payments | A deposited mark, "Apply Previous Balance", "Clear & Pay In Full", payments by order in Utilities, and a second Payment Summary |
| Customers | Gender, language and a picture; phone numbers on more reports |
| Products | Notes and a special price |
| Options | A title for each of the nine points boxes, the representative's state, zip and country, a baseline price update choice |
| Languages | A translations table; French and Spanish words for the invoice |
| Reports | A watermark or image on the invoice, an A4 label size (29.7 mm x 52.5 mm), business helper groupings |
| Database | A newer layout than 13, a `.AV4BK` backup file type, "Auto Open", repair and compact, and a check that refuses a database made by a later version ("Your current database was created with a later version of AV4.") |

Registration, the ten-customer evaluation limit and its messages are
unchanged.

## What it means for the port

Jim chose on 2026-12-24 that the port matches 5.12.8, built on the 5.8.30
source: port from the source first, then add what 5.12.8 added.

- Customers run 5.12.8 or near it, so their databases have a newer layout
  than 13. [Import](../../issues/import-a-legacy-database.md) has to read
  that layout, and must not lose the inventory, notes, special prices and
  marks listed above.
- The order sums in 5.12.8 could differ from 5.8.30 in ways text alone
  does not show. Orders saved by 5.12.8 are the check: see
  [match the 5.12.8 release](../../issues/match-the-5-12-8-release.md).
- Refusing a database from a newer version (AVF-006) is what 5.12.8
  itself does.
