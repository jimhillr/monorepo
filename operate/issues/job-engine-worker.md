---
kind: todo
priority: priority
tags: [agent-generated]
epic: Job engine
order: 10
added: 2026-12-14
---

Build the job engine of [operate decision 0003](../docs/decisions/0003-job-engine.md), phases 1 and 2, on the Cloudflare free plan (Jim chose it 2026-12-14). Define the job file format (`<project>/jobs/<name>.toml`: schedule and time zone, what to run, timeout, credentials by name, record location, who is told) and add a `job-engine` reader to `chores schedules`. Then a `jobs` Worker in `operate`: one Durable Object whose alarms schedule runs (no Cron Trigger), a Workflow per run running Rust steps, per-run credentials from secret management, a JSON record of each run on a data branch, and an alert through the watchdog on a change, a failure or a missed run. Infra and deploy through IaC and Push Main CI/CD only, with a cost.toml entry and a load eval for any route.
