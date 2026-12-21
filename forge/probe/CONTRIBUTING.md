# Contributing to forge/probe

## Getting Started

Install the toolchain with mise (see the root [AGENTS.md](../../AGENTS.md)
"Dev commands"), then:

```bash
cd forge/probe
mise install
mise run ci
```

The pure logic in `src/lib.rs` runs natively with `cargo test`; the
workers-rs glue compiles under `--target wasm32-unknown-unknown`.

Locally, `wrangler dev` has no `SECRETS` binding, so a run records "no
SECRETS binding" and never reaches GitHub. That is by design: a probe run
only ever goes to GitHub with a token from secret management.
