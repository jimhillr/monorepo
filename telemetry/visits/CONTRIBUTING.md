# Contributing to telemetry/visits

## Getting started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd telemetry/visits
mise install
mise run ci
```

## Rules

- Nothing that could single out a visitor is ever kept: no address, no
  browser name, no ID, and no list of visits. A new field in `Today` or
  `Past` needs that said in a test.
- No Workers code here: a product's own Durable Object stores what
  `count.rs` hands it.
- A change here changes every product that counts this way. Each one's
  privacy page says what is counted, so change those words first.
