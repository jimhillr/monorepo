# Contributing to feedback

## Getting started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd feedback
mise install
```

## Build and test

```bash
mise run ci     # what CI runs: fmt, clippy (host and wasm32), build, tests
mise run test   # tests only
mise run fix    # format and apply safe clippy fixes
```

## Rules for these libraries

- **No I/O in `model`.** It builds for a product's Worker, a browser and
  native tools alike, so it reads no files, network or environment. Senders
  and storage live in the later crates.
- **A user type never gains a field quietly.** A new field on
  `UserFeedback`, `Vote` or `SupportRequest` is something more a person
  sends, so it changes FDBK-003 and needs Jim's approval first.
- **Free text a person wrote is scrubbed** with `clean` before it is kept.
  Staff review text is not: staff may quote what a page shows.
- **`feedback.jsonl` lines stay readable.** A change to a line's fields
  keeps the old lines parsing; add a test with the old line.
- **Tests name the requirement** they check (`evals.toml` maps them), and
  every user type has a test that its body parses back the same.
