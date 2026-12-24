---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Start checks from pane"
order: 10
added: 2026-12-24
---

Show **Run now** on the Health page for every light whose check runs on our job engine ([decision 0006](../docs/decisions/0006-start-checks-from-pane.md)), starting with "Threats: advisories" (`dependency-audit`). Start when [lights-report-job-engine](lights-report-job-engine.md) has landed, since the light must read the job's report first. The engine already lets it be started (`STARTABLE` in `operate/job_engine/src/run.rs`); pane starts only the jobs in `pane_model::job_reports::JOBS`, so add it there or give a light its job's name. After a run, reload the lights. A check still on GitHub shows no button. $0.
