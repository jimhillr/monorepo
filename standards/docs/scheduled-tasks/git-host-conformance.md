---
name: Weekly git host conformance
runner: claude
schedule: "47 14 * * 1"
timezone: America/New_York
state: off
trigger: trig_01NNnK57yFq659Dhhg5eUUXm
---

# Weekly git host conformance scheduled task

The prompt of the "Weekly git host conformance" scheduled task in the
Claude project: every Monday at 14:47 New York it starts a fresh run (a
short project thread, in the project's default environment) that runs
the forge conformance suite (forge decision 0001) push-only against
GitLab from `main`, with a GitLab token from secret management, keeps the JSON
report in the project files, tells Jim only when a case's status changed
or the run couldn't happen, and resolves its own thread.

**Off (2026-12-14).** Jim: "I don't really want agent jobs but rather
deterministic jobs that can ensure accuracy", and "I don't want this kind
of thing running in agents or in forges. We need a job engine somewhere
in our design standards." The check moves to the job engine
([operate decision 0003](../../../operate/docs/decisions/0003-job-engine.md),
phase 3); until then this task stays off and is deleted once the job
runs. The prompt below is what it ran.

History:

- 2026-11-28: created with the forge conformance suite, bound to one
  standing session (`session_012EWF9dTb38ouZoPFh2fPZd`) that rebuilt a
  scratch clone from staged patches.
- 2026-11-30: forge-sandbox retired; the run targets `gitlab-monorepo`
  only.
- 2026-12-07: the suite runs from `main`; case 1 needed the merge
  account allowance, which landed in
  [PR #1272](https://github.com/jimhillr/monorepo/pull/1272).
- 2026-12-14: the run failed for lack of `GITLAB_MONOREPO_TOKEN`, which
  the standing session's Default environment no longer holds. Replaced
  by a fresh-run task (`trig_01NNnK57yFq659Dhhg5eUUXm`) that gets its
  token from secret management; the old task (`trig_01RKVL5iseDDcjuHBmkWfK6m`)
  is switched off.
- 2026-12-14: switched off the same day, pending the job engine.

## Prompt

```text
Weekly git host conformance (Mondays 2:47 PM New York) for Jim's Claude project on the monorepo (GitHub jimhillr/monorepo and GitLab jim.hill.r/monorepo are parallel forges; the gate is main's only writer). This prompt is kept in standards/docs/scheduled-tasks/git-host-conformance.md on main; the suite is forge decision 0001 and forge/docs/user/README.md. This run is short (no code changes, no PR, no checklist) and resolves its own thread at the end.

1. Work in the jimhillr/monorepo clone at the head of main (fetch and check out origin/main). Run `mise install` in forge/ and chores/ if mise is present, so the repo's pinned Rust toolchain builds them.
2. Get a GitLab token from secret management without ever printing it: `export GITLAB_MONOREPO_TOKEN="$(cargo run --quiet --manifest-path chores/Cargo.toml -- creds token gitlab.com)"`. Never echo, log or write the value anywhere. If that fails, go to step 6.
3. From forge/, run `cargo run --quiet -- conformance --host gitlab-monorepo --push-only --report <scratch>/conformance.json`. Push-only makes at most 4 writes and opens no merge requests. Stop at once on any 429 or rate-limit answer (then run `chores creds stop gitlab.com --reason "<what>"`).
4. Copy the report to /mnt/project-files/forge/conformance/gitlab-monorepo-<YYYY-MM-DD>.json (make the folder if needed), and check it holds no token (grep for glpat).
5. Compare each case's status with the newest earlier report in that folder (or, if none, /mnt/project-files/git-provider-agnostic/conformance-gitlab-monorepo-2026-12-07.json, where cases 1, 2 and 12 pass and 3 to 11 are not applicable). If no case's status changed, post nothing.
6. Only if a case's status changed, or the run couldn't happen (no token, build failure, a 429), post_message one short message for Jim: which case changed and why, quoting the failing check's detail and any owner step the report names, or what failed. Link the report file.
7. Call set_thread_resolved with resolved true, and end the turn with no_reply_needed (or after the post in step 6).
```
