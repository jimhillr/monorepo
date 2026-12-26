---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The admin CLIs the audit and hooks run have unit tests for their logic but nothing that runs the binaries: no `trycmd` or `CARGO_BIN_EXE` test in `chores`, `cost`, `threat` or `evals` (only `royalty/cli/tests`, `homer` and `my_lang` have them), so argument wiring, `--root` defaults and exit codes ([contract issue](../../standards/issues/cli-exit-code-contract.md)) are untested; a renamed flag breaks `audit.sh` or a workflow only at run time. Add `trycmd` transcripts (`--help`, one clean run against a fixture repo, one finding with exit 1, one tool error with exit 2) to each, copying homer's setup. [cli-uat-trycmd-transcript-tests-help.md](../../deploy/issues/cli-uat-trycmd-transcript-tests-help.md) covers recipe_gen and my_lang only. Evidence: [tooling pattern-drift report](../../standards/docs/audits/2026-11-29-tooling-pattern-drift.md), finding 10.
