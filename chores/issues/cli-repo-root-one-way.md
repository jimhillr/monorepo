---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The admin CLIs find the repo root five different ways: `chores` walks up to a folder with `AGENTS.md` and `issues/README.md` (`chores/src/main.rs:364`), `cost` to `standards/radar/limits.toml` (`cost/cli/src/main.rs:234`), `threat` to its settings file (`threat/cli/src/main.rs:166`), `evals` to `naming.md` (`evals/cli/src/check.rs:459`), and `pane_snapshot` asks `git rev-parse --show-toplevel` and calls the flag `--repo`. `chores` takes `--root` both globally and per subcommand; the others per subcommand. Moving any marker file silently breaks one CLI. Write the pattern into "Admin CLIs" in [rust.md](../../standards/docs/rust.md#admin-clis): `--root` on every subcommand that reads the repo, defaulting to the nearest ancestor holding `AGENTS.md` (the one file every clone has), with the same error text; then move cost, threat, evals and pane_snapshot to it, one small commit each. Evidence: [tooling pattern-drift report](../../standards/docs/audits/2026-11-29-tooling-pattern-drift.md), finding 3.
