---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 20
added: 2026-12-26
---

Give projects that don't deploy a way to prove a requirement in production. Eval coverage counts only requirements met on production evidence, and the only production stage that runs today is `cd`, after a deploy to a `DEPLOY_URL` (`steps.deploy.outputs.deployed` in `.github/workflows/mise-projects.yml`). Of the 43 projects counted on 2026-12-26, 31 have no `DEPLOY_URL` in any `mise.toml`: libraries, commands, rules, private Workers and products not built yet. The eleven of them that already have requirements (access, auth_sdk, bogan, feedback, homer, luggage, my_lang, operate, reliability, royalty, tofu_state) are all at 0%, homer and my_lang even though their evals list `cd`. (tofu_state deploys from its own workflow, so it has [its own to-do](../../tofu_state/issues/run-cd-evals-after-deploy.md).) So writing requirements can't bring the repo near the 80% line on its own.

Decide with Jim what counts as production for each sort, since it changes what green means, then build it:

- **A command** (chores, cost, homer): its release binary, run as people run it. [trycmd-cd-and-script-kind](trycmd-cd-and-script-kind.md) is this part.
- **A private Worker** (operate, auth_sdk's account service): it deploys with no public address, so its `cd` evals need another way in, such as a pushed health report.
- **A library** (pay, product_db, access): a live product that uses it, by naming that product's `cd` eval, so one check proves both.
- **Rules and tooling** (standards, iam, performance): a scheduled check of the real repo or live systems, stored as an `observe` result. It runs on the job engine, not a forge schedule ([operate/AGENTS.md](../../operate/AGENTS.md)).

A `ci` pass must not simply be relabeled as production. Update "Stages" and "Eval coverage" in [standards/docs/evals.md](../../standards/docs/evals.md) in the same PR. Part of the [evals roadmap](../docs/roadmap.md).
