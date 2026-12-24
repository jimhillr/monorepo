# Contributing to reliability/spikes/restore_trial

## Getting Started

Install the toolchain with mise (see the root [AGENTS.md](../../../AGENTS.md)
"Dev commands"), then:

```bash
cd reliability/spikes/restore_trial
mise install
mise run ci
```

What the trial sends and how it reads the answers is in `src/data.rs`,
`src/answers.rs` and `src/names.rs`, tested with `cargo test`. Never run
`mise run deploy` by hand: it only works in CI, from `main`.
