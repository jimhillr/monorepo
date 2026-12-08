---
name: Weekly git host conformance
runner: claude
schedule: "47 14 * * 1"
timezone: America/New_York
state: live
trigger: trig_01RKVL5iseDDcjuHBmkWfK6m
---

# Weekly git host conformance scheduled task

The prompt of the "Weekly git host conformance" scheduled task in the
Claude project: every Monday at 14:47 New York it wakes one standing
session (`session_012EWF9dTb38ouZoPFh2fPZd`, not a fresh run) that runs
the forge conformance suite against GitLab and keeps the JSON report in
the project files. Written down here on 2026-12-05, when the inventory of
scheduled processes found it running with no doc in the repo.

**Stale (2026-12-05):** the prompt predates the gate and the GitHub
Apps. It rebuilds a scratch clone from 2026-11 patches, skips GitHub
"while jimhillr-agt is suspended", and waits for GitLab MR !30. Refreshing
it to run from `main` on both forges, or retiring it, is tracked in
[an issue](../../../jimhillr/issues/scheduled-tasks-off-or-stale.md).
Until then this doc records what runs, word for word.

History:

- 2026-11-28: created with the forge conformance suite.
- 2026-11-30: forge-sandbox retired; the run targets `gitlab-monorepo`
  only.

## Prompt

```text
Weekly conformance run (Mondays 2:47 PM Eastern). If the scratch clone is gone, rebuild it from monorepo main 7e169dd and `git am -3` /mnt/project-files/forge/patches/0001 through the newest one in order. Then, from forge/, run `cargo run -q -- conformance --host gitlab-monorepo --push-only --report` with GITLAB_MONOREPO_TOKEN, and never print it. forge-sandbox was retired on 2026-11-30. Copy the JSON to /mnt/project-files/git-provider-agnostic/. Stay under 150 writes an hour and stop on any 429. Don't touch GitHub while jimhillr-agt is suspended. Last result, 2026-11-30: cases 1, 2 and 12 pass, with jimhillr-gate allowed as the merge account (decision 0005). If the conformance suite has landed on GitLab main by now (MR !30), run from main instead of the patches. Tell Jim in the thread only if a case's status changed. Otherwise update the checklist quietly.
```
