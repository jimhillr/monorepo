# Contributing to auth_sdk/authz

## Getting started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd auth_sdk/authz
mise install
mise run ci
```

## Rules

- Keep it dependency-free and free of I/O: callers read files and
  secrets, this crate only parses and answers.
- Stay inside SpiceDB's syntax. A feature we add must parse and mean the
  same in SpiceDB, so moving to it stays a copy (decision 0001, "What it
  means for SpiceDB").
- Every new rule gets a unit test beside it, and every schema in the repo
  gets an `examples.txt`.
- Never log a relationship's subject: it is a person's account ID.
