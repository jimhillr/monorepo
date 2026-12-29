# Contributing to chores/license_rules

## Getting Started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"),
then:

```bash
cd chores/license_rules
mise install
mise run ci
```

A change here changes what `chores licenses` and the daily license audit
find, so run `mise run ci` in `chores` and `operate/job_runner/container`
too.
