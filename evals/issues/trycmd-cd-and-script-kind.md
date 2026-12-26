---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 70
added: 2026-11-26
blocked_by: [forge/issues/prebuilt-binaries-off-github.md, evals/issues/production-evidence-without-a-deploy.md]
---

What counts as production for a command is [evals decision 0001](../docs/decisions/0001-what-counts-as-production.md): the released binary, or the install its user guide gives, run daily on real input.

The `trycmd` kind is collected (from the `Testing ... ok` lines in the saved `cargo test` output). Still to do: the `script` kind, reading the named checks of controlled_chaos's scripted run once it has one (`issues/bevy-uat-scripted-mode-controlled-chaos.md`); and `cd`-stage `trycmd` evals against the released binaries of homer, cookbook/recipe_gen and my_lang, once their `smoke` task (`deploy/issues/cli-uat-trycmd-transcript-tests-help.md`) writes its output to `target/evals-reports/cd/cargo-test.log`. Each of those projects first needs a `docs/requirements.md` (Jim approves) and its case files named `tests/cmd/<ID>-<what>.toml`.
