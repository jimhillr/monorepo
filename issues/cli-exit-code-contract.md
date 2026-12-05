---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The checker CLIs share an unwritten exit code contract: 0 clean, 1 findings, 2 the tool itself failed (`chores`, `cost`, `threat`, `evals`, `royalty` all map an `Err` to `ExitCode::from(2)`), and callers depend on it: `standards/scripts/cost-check.sh` treats only 1 as "out of date", and the GitLab project jobs let an evals engine error (exit 2) through as a warning. Two break it: `design_system_cli check` returns 1 for both problems and errors (`design_system/cli/src/main.rs:310`), and `infra synth --check` reports stale files with `anyhow::bail!`, so drift and a crash are both 1 (`infra/src/main.rs:76`). Add the contract to "Admin CLIs" in [rust.md](../standards/docs/rust.md#admin-clis), and make those two return 2 on a tool error. Evidence: [tooling pattern-drift report](../standards/docs/audits/2026-11-29-tooling-pattern-drift.md), finding 4.
