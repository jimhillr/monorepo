# Contributing to operate/events

## Getting Started

Install the toolchain with mise (see the root [AGENTS.md](../../AGENTS.md)
"Dev commands"), then:

```bash
cd operate/events
mise install
mise run ci
```

`cargo test` runs the log's rules (`src/log.rs`) natively on real SQLite.
The workers-rs glue compiles under `--target wasm32-unknown-unknown`.

`mise run perf` runs the load eval: the Worker under oha on your machine.

## Adding an event type

Add it to `EventType` and `Data` in
[`envelope/src/event.rs`](envelope/src/event.rs), with a struct whose
fields are numbers, enums or the checked types in `field.rs`. Never a
`String` a person could have typed: the repository is public, and an event
can wake an agent.
