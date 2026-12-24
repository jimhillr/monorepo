---
kind: fix
priority: priority
tags: [agent-generated]
epic: "Traffic lights and read-only API / Phase 1: lights live"
order: 30
added: 2026-12-24
---

Give "Threats: advisories" a light from the job that does the check. Its daily audit moved from `all-dependency-audit.yml` to the job engine ([#1878](https://github.com/jimhillr/monorepo/pull/1878), `operate/job_engine`, `30 10 * * *`), which writes its report to R2 and tells pane nothing, so the light has been red as "No report" since the workflow's last scheduled run (2026-12-19) went 2 days old. Have pane read the job's latest report (a service binding, as the Account deletions light does, or a read-only R2 binding on `jhr-os-p1-qkefkb4y`), or have the engine post its report to pane ([decision 0003](../docs/decisions/0003-traffic-lights-and-read-only-api.md), "Revisit"). Red when the audit failed or its report is over 2 days old. Point the row in `standards/repo-health.toml` at it instead of the workflow's badge. The engine's audit covers lockfiles only (SEC-003, SEC-004), so also say where the nightly zizmor run over every workflow (SEC-005) goes now, or bring it back. Free-tier usage and the billing check run there too and will need the same. $0.
