# The database

The old program kept everything in one Microsoft Jet file per
representative, named `<something>.AV4DB` (an Access `.mdb` under another
name). A backup is the same file copied to `.AV4WK`. The layout is created
and upgraded by `Av4_Load.bas`; a `Versions` table holds one number, the
layout version, which is 13 in v5.8.30.

The port keeps the same tables in one SQLite file. The full column list,
with each column's legacy name, is
[`core/src/db/schema.sql`](../../core/src/db/schema.sql).

## Tables

| Legacy table | SQLite table | One row is | Key |
| --- | --- | --- | --- |
| `Customers` | `customers` | A customer: names, two addresses, three phones, email, status, discount, tax rates, brochures, points, delivery notes, business helper settings | number |
| `Orders` | `orders` | One line of a saved order: an item, or a total line. [How an order is saved](order-math.md) | customer, year, campaign, order, sequence |
| `Payments` | `payments` | A payment against an order. Amounts are negative | customer, year, campaign, order, sequence |
| `Products` | `products` | A product in one campaign's catalog: catalog number, page, description, price, regular price, stock on hand, earnings type | year, campaign, catalog number |
| `Options` | `options` | The single row of settings: representative, current campaign, taxes, charges, messages, print options | one row |
| `Earnings` | `earnings` | An earnings type: up to 15 sales levels and the percent earned at each | type code |
| `HelperPercents` | `helper_percents` | What a business helper earns on one earnings type | customer, type code |
| `Totals` | `totals` | The amount due to the company for one campaign. Thirty rows per year | year, campaign |
| `Expenses` | `expenses` | A business expense in a campaign | year, campaign, counter |
| `Mileage` | `mileage` | A business trip | none |
| `Comments` | `comments` | Up to five comment lines for a customer in a campaign | customer, year, campaign, type |
| `Notes` | `notes` | A customer's free-form notes | customer |
| `Dates` | `dates` | A date to remember for a customer (a birthday), with days of notice | id |
| `Versions` | `database_version` | The layout number | one row |

## What changes on the way to SQLite

| Legacy | SQLite | Why |
| --- | --- | --- |
| `Currency` columns (money, percents, rates) | `INTEGER` of ten-thousandths: 12.34 is 123400 | `Currency` is a fixed four-decimal number. Whole numbers keep it exact; SQLite's `REAL` would not |
| Text Yes/No flags | Kept as `'Y'` and `'N'` | So an import copies them as they are |
| Dates | ISO 8601 text | SQLite has no date type |
| The misspelled `Quanity` | `quantity` | |
| `Customers CC Number`, `CC Date`, `CC Name` | Not carried over as they are | Card details are stored only encrypted ([AVF-009](../requirements.md)); their columns come with [that step](../../issues/card-details-encrypted.md) |
| `PDAOrders`, `PDAOrderDetails`, `PDAOrderPayments`, and the `rhdinfo_`/`rhdrid_` columns | Dropped | Palm handheld sync, which the port leaves out |
| `OrdersWork1` to `6`, `ProductsWork*`, `ExpensesWork*`, `rptOrders` | Dropped | Scratch tables the old program filled to run a report. SQLite queries do that work |

## Older layouts

Databases in the wild have layouts from 2 to 13 (the archives hold ones at
2, 3, 4 and 5, and a few test files at 97 to 99). `Av4_Load.bas` upgrades
any of them one step at a time. The big steps:

- **Up to 3 (v5.6):** payments were lines inside an order (`PAYMENT`,
  `PAYMENTNET`, `BALANCE`, `BALANCENET` rows).
- **13 (v5.8):** "the major payment upgrade". Payments moved to their own
  `Payments` table; `HelperPercents`, `Mileage`, `Dates` and `Notes` were
  added along the way.

An importer has to do the same upgrade, or ask the customer to open the
file once in their newest AV4 first. That choice is an
[open to-do](../../issues/import-a-legacy-database.md).
