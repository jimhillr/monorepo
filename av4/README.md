# AV4

AV4 keeps a direct-sales representative's customers, orders, payments and
campaign totals on their own computer. Jim wrote the original for Avon
representatives in the late 1990s, in Visual Basic 6 with a Microsoft
Access database, and sold it as SierraSoft Ltd. People still use it, and
it can no longer be maintained.

This project ports it to Rust, as AV4 version 6: a desktop app built with Dioxus, with the
data in SQLite. Jim, 2026-12-24: "Ultimately, we should have a set of
requirements defined based on the original codebase that are all passing
on the new codebase."

## Where it stands

It is being built. The app starts and shows the main window; the screens
behind its buttons are not built yet.

- [`core/`](core/) is the `av4_core` crate: the old program's rules with
  no screen. It works out an order to the cent the way the original did,
  names balances, numbers customers and orders, finds a product for an
  order line, counts stock, takes in a product file's products, and
  creates the SQLite database with the original's tables and starting
  values.
- [`import/`](import/) is the `av4_import` crate: it reads a database
  file of the original, at any layout from 2 to 18, and
  [brings it into the new database](docs/legacy/import.md), checking that
  every order total and customer balance comes out the same. It also reads
  [product files](docs/legacy/products.md#importing-a-product-file).
- [`desktop/`](desktop/) is the `av4_desktop` crate: the desktop app. So
  far it is the main window of release 5.12.8, laid out from
  [the original form's numbers](docs/legacy/main-window.md), with New,
  Open, Close, Backup and Restore working on a SQLite file. Run it with
  `mise run dev`.
- [`parity/`](parity/) is the `av4_parity` crate: the
  [side-by-side test suite](docs/decisions/0003-side-by-side-test-suite.md)
  that will play one plan of made-up input on release 5.12.8 and on
  version 6 and list what differs. The plan, the runner and the comparer
  are built and tested; the part that presses and reads release 5.12.8
  on Windows is written and has not been run yet.
- [Requirements](docs/requirements.md) say what the original did and the
  port must do. Each one with a check names its tests in
  [`evals.toml`](evals.toml).
- [The original's files](docs/legacy/README.md) are mapped folder by
  folder and file by file, with the database, the screens, the reports
  and the order sums. The files themselves hold real customers' data and
  are [kept out of this repository](docs/legacy/what-stays-out.md).
- Customers run release 5.12.8, which has no source. What it added
  (inventory, invoice languages, order line notes and more) was read
  from the program: [layout 18](docs/legacy/layout-18.md) and
  [its windows and menus](docs/legacy/menus-5-12-8.md). The database is
  already that layout.
- [The port plan](docs/decisions/0001-port-av4-to-rust.md) and the
  [roadmap](docs/roadmap.md) give the steps; each step is a file in
  [`issues/`](issues/).

See the [user guide](docs/user/README.md) for who it is for, and
[CONTRIBUTING.md](CONTRIBUTING.md) to work on it.
