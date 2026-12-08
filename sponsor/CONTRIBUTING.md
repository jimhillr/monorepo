# Contributing to sponsor

## Getting started

```bash
cd sponsor
mise install   # Rust with wasm32, node, wrangler, worker-build
mise run ci
```

## Rules for the portal

- **Customer words only.** Pages say "sponsor", never "donate" or "tip";
  they never link to GitHub, the repo or internal docs, and they state the
  money facts plainly (cost decision 0001, AGENTS.md). A test fails on
  forbidden words.
- **No JavaScript, no cookies, no third parties.** The CSP has no
  `script-src`; keep it that way.
- **Escape everything** from a request or a file with `html::escape`.
- **Logic in plain Rust.** Keep rules in `catalog`, `go`, `pages` and
  `routes`, tested natively; `worker_glue` only connects them.
- **Switches are files.** Change `apps.toml` or `seats.toml` by PR; never
  change the live Worker by hand (risk decision 0003).
