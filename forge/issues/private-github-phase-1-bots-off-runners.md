---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 1: bots off runners"
order: 10
added: 2026-12-06
---

Move the bots off GitHub Actions ([plan](../docs/plans/2026-12-private-github.md), [decision 0009](../docs/decisions/0009-private-github.md)). Human review (292 runs in 16 hours on 2026-12-06), PR summary (244) and PR closed cleanup become webhook handlers on forge/merger or forge/reviewer (Workers Free, 0 new Cron Triggers); delete all-auto-review.yml and the */5 Gate Land cron (keep Gate Land as a manual break-glass workflow); replace all-codeql.yml with Semgrep in the checks (CodeQL can't run on a private repo on GitHub Free). The daily minutes ledger is the CI minutes job in all-free-tier-usage.yml (`chores forge minutes`, budgets in [ci-budgets.toml](../ci-budgets.toml), jobs kept 35 days); judge later phases on a week of it. Done when no workflow but CI runs on pull_request events.
