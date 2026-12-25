# Contributing to access

## Getting started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd access
mise install
```

## Build and test

```bash
mise run ci     # what CI runs: fmt, clippy (host and wasm32), build, tests
mise run test   # tests only
mise run fix    # format and apply safe clippy fixes
```

## Rules for this library

- **`Attention` holds numbers and days only.** Never add a text field to
  it, and never loosen `deny_unknown_fields`: pane reads it, and pane never
  sees what people wrote to a product (ACCS-001).
- **The page calls nothing.** It draws what the app gives it. The app reads
  the counts from its own Worker, which answers its admin only.
- **Every product gets the same order and words.** They live in
  `admin_area/src/inbox.rs`; a product only says which inboxes it has.
- **The default build has one dependency,** `serde`, so a Worker that only
  answers counts doesn't build a page.
