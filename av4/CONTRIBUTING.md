# Contributing to av4

AV4 is a Rust workspace: `av4_core` ([`core/`](core/)), the rules and the
database with no screen and no network; `av4_import`
([`import/`](import/)), which reads the original's database;
`av4_desktop` ([`desktop/`](desktop/)), the Dioxus desktop app; and
`av4_parity` ([`parity/`](parity/)), the side-by-side test suite.

## Getting Started

```bash
cd av4
mise install
mise run ci
```

`mise run ci` checks formatting, runs clippy with warnings as errors,
builds, and runs the tests. `mise run dev` starts the app. On Linux the
app needs GTK and WebKit (`libwebkit2gtk-4.1-dev libgtk-3-dev
libxdo-dev`); without them `mise run ci` still runs every test and only
leaves the program's start-up file unbuilt. How the desktop crate is
split, and how to add a screen, is in
[desktop/README.md](desktop/README.md).

## Porting a rule

1. **Read the original.** [docs/legacy](docs/legacy/README.md) says which
   file holds what. The port follows v5.8.30. The original source is not
   in this repository; ask Jim for `av4-5.8.30-source.zip`.
2. **Write the requirement** in [docs/requirements.md](docs/requirements.md)
   in the user's words. A new or changed requirement needs Jim's approval.
3. **Write the tests first**, named for the requirement
   (`avf_033_...` for `AVF-033`), with expected values worked out by hand
   from the original's code. Add the eval to [evals.toml](evals.toml).
4. **Port the rule** in `core/` until the tests pass. Say in the doc
   comment which original routine it came from.

Where the port differs from the original on purpose, write it down in
[order math](docs/legacy/order-math.md#differences-from-the-old-program-on-purpose)
or the page for that area.

## Rules that hold everywhere

- **No real customer data, ever.** Tests use made-up names. Never copy a
  row from a customer's database into a test, a doc or a commit. See
  [what stays out](docs/legacy/what-stays-out.md).
- **Card details only encrypted.** No column, test, log or message holds
  them in the clear (AVF-009).
- **Money is whole ten-thousandths** (`Money`), never floating point, and
  is rounded where the original rounded it. The one place a binary number
  is used is inside `Money`, where the original itself rounded one
  ([rounding](docs/legacy/order-math.md#rounding)).
- **The app works with no network.** A representative's data stays on
  their computer ([user trust](../standards/docs/user-trust.md)).
