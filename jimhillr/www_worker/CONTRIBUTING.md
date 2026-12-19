# Contributing to jimhillr/www_worker

## Getting started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd jimhillr/www_worker
mise install
mise run ci
```

## Rules

- Keep the request rules in `src/edge.rs`, with a test, free of Workers
  code; `src/glue.rs` only talks to the runtime.
- A new flag goes in `FLAGS` with a plain description, and the prerender
  marks its parts `data-flag="<key>"`. Only the home page may carry
  flagged parts: the Worker doesn't run for the 404 page or other files.
- Fail closed: anything unexpected hides a flagged part.
