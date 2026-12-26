---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 20
added: 2026-12-26
blocked_by: [operate/issues/job-runner-container.md]
---

Run production checks every day for the projects no deploy checks: rules and tooling (standards, iam, infra, performance, reliability) and private Workers (operate, auth_sdk's account service). What counts for each is [evals decision 0001](../docs/decisions/0001-what-counts-as-production.md). Libraries are done (the `used-by` eval kind), and commands are [their own to-do](trycmd-cd-and-script-kind.md).

It runs on our own [job runner](../../operate/job_runner/README.md), never a forge schedule, so it waits until that is seen working live.

1. Add an `observe` step to the job runner that checks out `main` and runs `evals run --stage observe` for every project whose `evals.toml` lists that stage. No step takes a command as text, so a rule check is a named one: its own eval kind naming a check in an allow-list in code (a `chores` or `cost` check to begin with), not a shell string.
2. For a private Worker, read the report it keeps in R2 about its real work and fail when it is late, missing or says the work wasn't done. The event hub's daily report covers OPER-001 and OPER-002 if it says what was delivered and parked. A health answer alone proves nothing.
3. Also run the `http` evals of every live site and public Worker then, such as the ones forge deploys rarely. One that hasn't deployed for 2 days turns amber today although nothing is wrong with it. [Forge](../../forge/issues/requirements-production-proof.md), [infra](../../infra/issues/requirements-production-proof.md) and [secrets](../../secrets/issues/requirements-production-proof.md) list what would prove each of their musts.
4. Keep the results where the verdicts and pane's Eval coverage light read them. Verdicts are computed on GitHub from the `evals-results` branch today, and a push there needs the [relay's write route](../../forge/issues/relay-worker-phase-3-switch.md); keeping them in R2 beside `reports/requirements.json` and computing the verdicts in the runner's `eval-results` step needs no forge write. Prefer that.
5. Show each new check can fail: a test with a broken input, beside the passing one.

Done when one rule and one private Worker have a green requirement on an `observe` result. Update "Stages" in [standards/docs/evals.md](../../standards/docs/evals.md) in the same PR. Part of the [evals roadmap](../docs/roadmap.md).
