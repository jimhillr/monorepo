# Contributing to deploy/spikes/versions_trial

## Getting Started

Install the toolchain with mise (see the root [AGENTS.md](../../../AGENTS.md)
"Dev commands"), then:

```bash
cd deploy/spikes/versions_trial
mise install
mise run ci
```

The logic in `src/plan.rs` and `src/tally.rs` is tested with `cargo test`.
`mise run dev` serves the Worker locally with version `a`'s site; crons run
on `GET /__scheduled` with `wrangler dev --test-scheduled`. Never run
`mise run deploy` by hand: it only works in CI, from `main`.
