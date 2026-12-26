# AV4 roadmap

AV4 is being ported from Visual Basic to Rust
([plan](decisions/0001-port-av4-to-rust.md)). The work is tracked as
issue files in [`../issues/`](../issues/).

## Product roadmap

### Now

- The rules core, `av4_core`: an order adds up as the original's did, to
  the cent; payments and balances; customer and order numbering; a new
  SQLite database with the original's tables and starting values.
- The desktop app, `av4_desktop`: the main window of release 5.12.8,
  with New, Open, Close, Backup and Restore on a SQLite file. Its other
  buttons say their screens are not built yet.
- [Requirements](requirements.md) written from the original, each with
  tests where the rule is ported.
- The original's files [mapped](legacy/README.md).
- The ported rules [read against the original](reviews/2026-12-26-white-box-review.md),
  line by line, and the rest of the code
  [in a second pass](reviews/2026-12-26-white-box-review-second-pass.md).

### Next

- Import a customer's old database: layouts 2 to 13 are
  [done](legacy/import.md); the layout 5.12.8 writes is
  [next](../issues/import-layouts-14-to-18.md).
- The [side-by-side suite](decisions/0003-side-by-side-test-suite.md)
  against release 5.12.8: its plan, runner and comparer are built
  (`av4_parity`); the Windows part is written and
  [waits for its first run](../issues/parity-windows-hands.md).
- Customers and Order entry on the desktop window, and the
  [main window's leftovers](../issues/main-window-leftovers.md).

### Later

- The remaining screens, then the twenty reports.
- A Windows installer and a guide for customers moving over.
- JF7 and SU5, the sister products, if Jim wants them: the same code with
  other names.

## Technical roadmap

- **Now:** `av4_core` and `av4_import` (Jet to SQLite), with `rusqlite`
  and no network, and `av4_desktop` (Dioxus desktop: the main window).
- **Next:** each screen on the desktop window.
- **Later:** release evals against the built app, so every `must`
  requirement has a check on what customers actually install; signed
  installers.
