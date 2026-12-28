---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 20
added: 2026-12-26
---

Check rules and tooling (standards, iam, infra, performance, reliability, cost, risk) against the real thing every day. What counts for each is [evals decision 0001](../docs/decisions/0001-what-counts-as-production.md). Libraries (`used-by`) and live sites (the job runner's `evals-observe` step) are done; private Workers are [their own to-do](private-worker-report-evals.md), and so are [commands](trycmd-cd-and-script-kind.md).

1. Add an eval kind that names a check in an allow-list in code, never a shell string. Begin with two that need no credentials and read only a checkout of `main`, such as `cost check` and the issue-file check.
2. Run it from `evals observe` (`cli/src/observe.rs`), which the [job runner](../../operate/job_runner/README.md) already runs daily and whose results the verdicts already count. The step writes out only the files evals reads (`is_eval_file` in `operate/job_runner/container/src/evals.rs`), so it needs the whole checkout for this, and the check's binary in the image.
3. Show each new check can fail: a test with a broken input, beside the passing one.

[Forge](../../forge/issues/requirements-production-proof.md), [infra](../../infra/issues/requirements-production-proof.md) and [secrets](../../secrets/issues/requirements-production-proof.md) list what would prove each of their musts.

Done when one rule has a green requirement on an `observe` result. Update "Projects with no deploy" in [standards/docs/evals.md](../../standards/docs/evals.md) in the same PR. Part of the [evals roadmap](../docs/roadmap.md).
