# AV4 roadmap

AV4 is being ported from Visual Basic to Rust
([plan](decisions/0001-port-av4-to-rust.md)). The work is tracked as
issue files in [`../issues/`](../issues/).

## Product roadmap

### Now

- The rules core, `av4_core`: an order adds up as the original's did, to
  the cent; payments and balances; customer and order numbering; a new
  SQLite database with the original's tables and starting values.
- [Requirements](requirements.md) written from the original, each with
  tests where the rule is ported.
- The original's files [mapped](legacy/README.md).

### Next

- Import a customer's old database
  ([issue](../issues/import-a-legacy-database.md)).
- The desktop window with the main menu
  ([issue](../issues/desktop-main-window.md)), then Customers and Order
  entry.

### Later

- The remaining screens, then the twenty reports.
- A Windows installer and a guide for customers moving over.
- JF7 and SU5, the sister products, if Jim wants them: the same code with
  other names.

## Technical roadmap

- **Now:** one crate, `av4_core`, with `rusqlite` and no network.
- **Next:** `av4_import` (Jet to SQLite) and `av4_desktop` (Dioxus
  desktop). Add Dioxus desktop to the tech radar with the first screen.
- **Later:** release evals against the built app, so every `must`
  requirement has a check on what customers actually install; signed
  installers.
