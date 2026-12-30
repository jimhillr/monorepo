---
name: start-a-new-task
description: Pick the next TODOs or FIXes of one project from this monorepo's issue files (issues/ folders), following its priority rules, and complete them end to end with tests in one draft pull request. Use when asked to "start a new task", "work the next issue", or for scheduled autonomous work on the repo.
metadata:
  replaces: agent_copilot/prompts/start-a-new-task.md
---

# Start a new task

Complete several issues of one project in one pull request (Jim, 2026-12-30:
"we should try to do more than 1 todo per PR before committing. Those todos
should be a part of the same project"). Read `AGENTS.md` at the repo root first.

## 1. Find a batch

Run the pick first; it applies every rule below and prints the issue's
text and its epic notes, so you don't need to read the issue list or the
READMEs yourself. It also names the project's next to-dos to finish in the
same PR (3 in all; `--batch 5` for small ones). Read those files too:

```bash
cargo run --quiet --manifest-path chores/Cargo.toml -- next-task
```

Add `--project <name>` when your thread is scoped to a project, and
`--skip <path>` for an issue an open PR already handles. A coordinator
starting several threads runs it once with `--count <n> --exclude
<projects or epic:names other threads have> --working <one project per working thread>` to get one
pick, with its batch, per project.
Your judgment is only whether the pick is really workable now (a phase
that needs something first, a human task it waits on); if not, run it
again with `--skip`. Leave a to-do out of the batch when it needs Jim for a
different reason than the rest or would make the PR too big to review
("How much goes in one PR" in `standards/docs/pull-requests.md`). The rules it applies, for reference:

Be eager: take the first issue that qualifies under these rules.

1. An issue is a file in an `issues/` folder (one file per issue, format in
   `standards/docs/issue-management.md`) or a code comment starting with
   `TODO` or `FIX`. `mise run //:issues` lists the files, priority first.
2. Skip anything tagged `agent-ignore`, and never take work from
   `issues/human/`: those tasks need a person. If an issue turns out to need
   one (a dashboard, a secret, a sign-off), add a file to `issues/human/` for
   that part, saying why it can't be automated and linking its runbook in
   `standards/docs/runbooks/`, which you write in the same PR (the format
   is under "Human issues" in `standards/docs/issue-management.md`).
3. Never work in a project with `status = "hold"` in `genai/priorities.toml`,
   and in a `status = "low"` one only on a `priority` fix or a user hazard.
4. Skip a to-do that waits for an open one (`blocked_by`) or that a planned
   migration replaces (`replaced_by`); the pick does this. Before you start
   any fix, also look for a plan or to-do that retires what is broken. If
   there is one, work the migration and add the missing field to the fix
   (`standards/docs/issue-management.md`, "Which to-do comes first").
5. Search in this order and stop at the first hit:
   1. `priority: user-hazard` issues in any project: someone using a live
      product can be harmed today. The product share doesn't apply to them.
   2. `priority: priority` issues of each focus project in
      `genai/priorities.toml`, highest `usage` first (a project's sub-projects,
      such as `cahokia/web/issues/`, count as part of it). Within an epic, take the earliest phase and
      lowest `order`.
   3. Any other issue, priority before backlog, and `polish`
      only when neither is left in any project.
   4. `TODO`/`FIX` comments anywhere in the code.
   Read the folder's `README.md` too: it has the epic's notes and what a
   phase needs first.
6. **Product share (Jim, 2026-11-28).** "At least 50% of all of my claude
   credits are being used on product work." When the threads working now
   (`--working`) and the PRs merged on `main` in the last week put
   products under half, take the first product issue in the order above
   instead of the first issue. The plane is `plane` in the project's
   `docs/project.toml`; the dev and shared planes
   are the other half, and the report names each plane. It is soft: with
   no product issue left, take the dev- or shared-plane one, and a thread scoped with
   `--project` skips it. The rule is under "Product share" in decision
   0013.
7. If nothing qualifies, investigate the codebase, record a few real issues as
   issue files in the right `issues/` folder, and open a PR with just those.

## 2. Set up

Install the project's tooling with the commands in the **Dev commands** section
of `AGENTS.md`, from the repo root and again inside the project you will change.

## 3. Do the work

Work the batch one to-do at a time, a commit each, on one branch. Open the PR
when all of them are done, not after the first.

- If one issue is too big for a PR on its own, break it into smaller issues instead:
  one issue file each, written with the `write-issue` skill (tagged
  `[agent-generated]`, sharing an `epic` and an
  `order` when they are phases of one piece of work), delete the original
  issue's file, and open a PR with only that change (docs only, so no CI).
- Otherwise, use test-driven development:
  1. Write failing tests for the issue (see `standards/docs/testing.md`).
     A UI change gets a Rust test of the screen; add a browser test only
     for what a browser must prove (E2E-001), in Rust with Skyvern's
     rustwright first, playwright-rs next, TypeScript last (E2E-009).
  2. Implement until they pass, then add tests for edge cases you notice.
  3. Run the CI task from **Dev commands** for every project you changed and fix
     everything it reports.
  4. Update documentation affected by the change (`standards/docs/documentation.md`).
  5. Delete the issue's file (or remove the `TODO`/`FIX` comment) in the same
     PR, and any to-do the pick says it replaces.
- Out-of-scope improvements you spot: add an issue file tagged
  `[agent-generated]` (the `write-issue` skill), or leave a `TODO (agent-generated): ...` comment next
  to the code, instead of fixing them.
- If you learned something that would help the next agent, add it to
  `AGENTS.md` or the relevant skill rather than a tool-specific file.

## 4. Deliver

Follow the `open-pull-request` skill. One PR for the batch; its description
names each to-do it finishes.
