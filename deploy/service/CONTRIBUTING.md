# Contributing to deploy/service

## Getting Started

Install the toolchain with mise (see the root [AGENTS.md](../../AGENTS.md)
"Dev commands"), then:

```bash
cd deploy/service
mise install
mise run ci
```

`cargo test` runs the rules natively. `mise run conformance` builds the
Worker and runs the conformance cases against it under `wrangler dev`.

## Changing the rules

- Every rule is in `src/target.rs` or `src/run.rs`, which wait on nothing
  and take the time as an argument. Keep `src/object.rs`, `src/cloud.rs`
  and `src/glue.rs` free of decisions.
- Save the target before anything happens outside, and read it again
  after: other calls run while a call outside waits.
- A step can happen twice, when the Worker stops after it worked. Keep every
  step safe to repeat.
