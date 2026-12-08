---
kind: todo
priority: priority
tags: [agent-generated]
epic: Incident 2026-12-08 gate-split-main
order: 10
added: 2026-12-08
---

Incident: [2026-12-08 the gate split main](../incidents/2026-12-08-gate-split-main.md). Jim, 2026-12-08 13:54 UTC: "As a part of our incident postmortem we should have a monitor / page go out if our gate is broken for more than 30 minutes."

On 2026-12-08 the gate couldn't land anything from 13:11 UTC, but it was never "stopped": it kept trying to catch GitHub up, so the stop alerts from [forge-gate-stop-pages-jim](../../../forge/docs/issues/forge-gate-stop-pages-jim.md) wouldn't have fired. Jim found out 17 minutes later because #1299 hadn't landed.

Page Jim once, through the paging path in [operate decision 0002](../decisions/0002-observability.md) (GitHub Mobile, and email for high urgency), when for 30 minutes or more any of these holds: the coordinator is stopped; a forge's main differs from the ledger; the last lease of each kind failed; or a change has been ready (approved, checks green) without landing. Judge it from outside the merger (the watchdog, or a documented scheduled workflow until the watchdog exists), so a dead merger pages too. Read the coordinator's state (`GET /v1/coordinator`) and, as a cross-check, the open approved and green pull requests on GitHub. The page names the cause, the PRs held and the break-glass runbook to follow. One page per outage, and a note when it clears. The schedule is documented like every other one (SCH rules, `standards/docs/scheduled-tasks/` or the workflow's own file).

Done when a drill that holds an approved, green PR for 30 minutes pages Jim once, and recovery sends one all-clear.

Started 2026-12-08: the merger pages from inside (an @mention of `PAGE_LOGIN` on the oldest held pull request, once per outage; "Paging when the gate is broken" in [forge/merger/README.md](../../../forge/merger/README.md)). What remains is the outside check, so a merger that is down or whose cron stopped pages too: the watchdog (or, until it exists, a documented scheduled check) reads `GET /v1/coordinator` and pages when it fails or shows a change ready for 30 minutes.
