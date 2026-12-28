---
kind: todo
priority: priority
tags: [agent-generated]
epic: Provable picks
order: 60
added: 2026-12-27
---

Refit the yearly win chances with a job on our own [job runner](../../operate/job_runner/README.md), so that nobody has to remember it. Today it is a step by hand ([runbook](../docs/runbooks/yearly-curve.md)), and a season that starts without it gets no proven side at all (`Yearly::is_for`). The job runs once a year, after the Super Bowl; the first run is due in February 2027. It runs `bear_down curve`, which downloads nflverse's games and rewrites the two files in `data/yearly-curve/`, and opens a pull request with the old and the new numbers side by side. It never lands anything: a person or an agent then updates the numbers held in the tests and the docs, as the runbook says, and Jim approves. If nothing changed or the download failed, it says so and opens nothing. Like every scheduled process it is visible in pane, has its schedule in the repo, and is documented: the job runner's README lists it, and the runbook's "Who" line changes from "No schedule runs it, on purpose". The job runner's steps read the repo and write nothing today, so settle first how it may open a pull request, with the least access that will do. If that isn't ready by February 2027, do the refit by hand from the runbook and keep this open for the next year.
