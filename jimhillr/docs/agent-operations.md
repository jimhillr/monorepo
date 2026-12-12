# How agents work in this repo's Claude project

Operating notes for the Claude project's coordinator and threads: how Jim
wants to be asked for things, how threads are started, which scheduled
tasks exist and what the forges need right now. The rules themselves are
in the root [AGENTS.md](../../AGENTS.md) and the standards; this page holds
what used to live only in Claude memory, which is now short-term (Jim,
2026-11-29, see "Claude memory is short-term" in AGENTS.md). When a note
here turns into a rule, move it to the owning doc and leave a link.

## Working with Jim

- **One thing at a time (Jim, 2026-11-29).** Give Jim one item at a time,
  as a card with a Done button, and plan and test the sequence before
  asking. A short note of how many items wait on him is fine. Nomenclature
  and other open questions also go one card at a time (2026-11-28).
- **Ask, don't idle.** A thread waiting on Jim asks him with a question or
  a card and posts right away; it never sits as "ready for review" (project
  instructions; AGENTS.md "Never idle without saying why").
- **Only show a PR when it needs him.** While a PR is a draft or its checks
  are pending or red, don't attach it as a deliverable or word a reply as a
  hand-over; tell Jim once it is green and out of draft (2026-11-26).
- **Humans approve, automation merges (2026-11-28).** Jim's job is to tap
  Approve. The merger (`forge/merger`) checks the rules and merges; agents
  never merge by hand and never ask Jim to tap Merge. Word cards as
  "Approve MR !N".
- **He works from his phone.** Prefer steps he can do with a tap (Approve
  in GitLab, a decision card) over pasting or typing. Never ask him to
  paste CI configuration: GitLab CI is the root `.gitlab-ci.yml`, a
  Jim-only path changed by normal PRs (forge decision 0012).
- **Moved PRs keep their description (2026-11-28).** When work moves to
  another forge or a new PR, copy the original description word for word.
  If it is truly lost, regenerate it with `chores pr-body` and say so at
  the end of the body, never instead of it.
- **Cost in every question.** See "Cost in every decision question" in
  AGENTS.md.

## Starting threads

- Keep at least 5 threads working on different projects, and prefer
  product work (at least half; "Product share" in AGENTS.md). Luggage and
  starcraft are on hold (`issues/README.md`).
- Start no threads while any session reports overage, or when the credit
  window check says HOLD.
- Read-only audit runs (agent actors) start only with headroom in both the
  five-hour and the seven-day window, at most as many as the check's
  "actor runs allowed" says (Jim, 2026-11-29). Their findings go to
  `/mnt/project-files/audits/inbox/` and land in one harvest MR a day.
- Burst-started threads can pick the same work. Before starting, check the
  open MRs and PRs, and redirect a duplicate.

## Forges right now

- GitLab (`jim.hill.r/monorepo`) merges and push-mirrors `main` to GitHub,
  where GitHub Actions still deploys. Never merge on GitHub while the
  mirror runs (2026-11-29). Jim adopted the no-primary two-forge design on
  2026-11-29; until its gate ships, this interim holds.
- Write budgets are in `standards/reviewers.toml` `[budgets]`: at most 5
  threads touching a forge at once, the daily MR or PR cap per host, 150
  writes an hour per account, and stop on any rate-limit answer.
- GitLab's merge method is fast-forward with squash (forge decision 0001
  point 7). An MR is blocked after any other merge until it is rebased;
  don't suggest merge commits.
- GitLab CI skips draft MRs. After marking one ready, start a pipeline with
  `POST /projects/:id/merge_requests/:iid/pipelines`.
- Never put a token in a git remote URL: git LFS prints the URL. Use
  `chores creds` as git's credential helper.

## Scheduled tasks

Claude scheduled tasks on the project, with the prompt each one runs.
Tasks that start a fresh run each time can't be edited: to change one,
delete and recreate it, then update this table. A task bound to the
coordinator's own session runs without tools, so never bind one there.

| Task | When | Trigger | Prompt |
| --- | --- | --- | --- |
| PR triage | 7:50, 12:50, 17:50 New York | `trig_01D1vk2mAqjFETSwwsVbZPMH` | [pr-triage.md](../../standards/docs/scheduled-tasks/pr-triage.md) |
| Weekly credit pacer | hourly at :53 UTC; switches itself off at 90% of the week, Jim turns it on after the reset | `trig_018Qg5CEBGqpH6HjfeoaW7yn` | [weekly-credit-pacer.md](../../standards/docs/scheduled-tasks/weekly-credit-pacer.md) |
| Weekly deep project review | Mondays 6:36 New York | `trig_01EKSejBeFtAReES6aGsqf4D` | the `deep-project-review` skill |
| Weekly human issues digest | Mondays 5:41 New York | | the `human-issues-digest` skill |
| Memory harvest | daily 00:20 UTC | | [memory-harvest.md](../../standards/docs/scheduled-tasks/memory-harvest.md) |

The old credit window triggers `trig_01PYbUoxdB6U3S7eQ4K8BRM3`,
`trig_016CuF4voHSJ7JxyxFkqfUoo` and `trig_01RihFbnjsBMCe7EERsRZ1DN` are disabled; don't re-enable them.

The table above is being replaced by the generated inventory of every
scheduled process, agent tasks, workflow crons and Worker crons alike
(`chores schedules`; rules in
[scheduled-tasks/README.md](../../standards/docs/scheduled-tasks/README.md)).
Each agent task has a doc with front matter there; when you create,
change or delete one, update its doc and run `chores schedules --live`
on a `list_triggers` export.
