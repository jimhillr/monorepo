---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

`standards/scripts/royalty-check.sh` fails open: when `cargo build -p royalty_cli` fails it prints "royalty check could not build" and exits 0, so a royalty CLI that no longer compiles silently drops every RTOML-* check (errors, not warnings; ROY-001 runs before the build and still works), so the audit passes on every hook and in PR CI. Only the cargo-missing case should skip. Make a build or run failure exit 1 (or 2, see [the exit code issue](../../standards/issues/cli-exit-code-contract.md)), add a case to a test, and do it as the `chores royalty-check` port the [shell port issue](../../standards/issues/code-quality-phase-2-port-shell-scripts.md) already names, deleting the script. Evidence: [tooling pattern-drift report](../../standards/docs/audits/2026-11-29-tooling-pattern-drift.md), finding 1.
