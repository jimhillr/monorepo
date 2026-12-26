# Contributing to infra/plan_rules

## Getting Started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"),
then:

```bash
cd infra/plan_rules
mise install
mise run ci
```

A change here changes what Infra Plan, Infra Apply and the drift check
count, so run `mise run ci` in `infra` and `operate/job_runner/container`
too.
