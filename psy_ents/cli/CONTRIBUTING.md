# Contributing to psy_ents/cli

## Getting started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd psy_ents/cli
mise install
mise run ci
```

## Rules

- Rust only. The drawing kit from version 3 stays as it is; this CLI only
  reads its SVG.
- Never add a seat that calls a model or signs in to an account without a
  new decision: Jim uses only his Google AI Pro plan (decision 0002
  points 5 and 6). Tests use `FakeSeat`.
- Never word a prompt to get around a model's safety filter. A refusal is
  a failed try.
- Every file effect is declared with `#[expect(clippy::disallowed_methods,
  reason = "...")]` on the function that does it (SEC-010, SEC-011).
- Pictures are big files: approved ones go to Git LFS, tries and batches
  stay out of git. Only the small `run.toml` records are committed.
