# Contributing to pay

## Getting started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd pay
mise install
```

That installs Rust with rustfmt, clippy and the `wasm32-unknown-unknown`
target.

## Build and test

```bash
mise run ci     # what CI runs: fmt, clippy (host and wasm32), build, tests
mise run test   # tests only
mise run fix    # format and apply safe clippy fixes
```

## Rules for this workspace

- **No I/O and no runtime.** Adapters build requests and parse answers;
  the caller sends them through `pay_core::Transport`. That keeps every
  crate building for `wasm32-unknown-unknown` (CI checks it).
- **No vendor SDKs and no JavaScript.** Each seat is a thin hand-written
  client pinned to one API version, tested against fixtures.
- **Money is integer cents** (`pay_core::Money`), never a float.
- **Keys never print.** Take a `SecretKey`; never add `Display` or serde
  to it, and never put a key in an error.
- **Attribution is closed.** A new placement is a new `Placement`
  variant, so every report has to handle it.
- **A new seat** (Polar, BTCPay) is a new crate in this workspace that
  implements `pay_core::Seat`, with its own fixtures, and its row in
  [reliability/docs/vendors.md](../reliability/docs/vendors.md) (row 16).
