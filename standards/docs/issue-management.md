# Issue Management Standards

This document defines how issues, tasks and TODOs are tracked in this
monorepo. Work is tracked in the repo, not in GitHub issues.

## Issue Tracking Locations

1. **Issue files** - one Markdown file per issue, in an `issues/` folder
   (decision [0006](decisions/0006-one-file-per-issue.md)):
   - `<project>/issues/` in the project that owns the work (any project or
     sub-project folder, such as `pane/` or `cahokia/web/`). There is no
     repo-wide list: see
     [Which project owns an issue](#which-project-owns-an-issue).
   - `issues/human/` for tasks only a person can do (see
     [Human issues](#human-issues)).
2. **TODO comments** - in-code markers for specific issues
3. **FIX comments** - in-code markers for bugs or problems

There are no `ISSUES.md` or `HUMAN_ISSUES.md` files any more. Many agent PRs
run in parallel, and when they all edited the same few list files they kept
conflicting. Adding an issue now adds a file, and closing one deletes it, so
two PRs only conflict when they change the same issue. `mise run //:audit`
fails (ISS-001) if an `ISSUES.md` or `HUMAN_ISSUES.md` comes back.

## Which project owns an issue

Every issue has one owner (Jim, 2026-12-26: "we have a lot of issues not
assigned to a project in a folder called Repo-wide. We shouldn't have
those"). `mise run //:audit` fails (ISS-006) on an issue file in the root
`issues/` folder; only `issues/human/` lives there. Work that touches many
projects goes to the project whose rule, command or workflow it changes:

| The work changes | Owner |
| --- | --- |
| A rule every project follows, or a sweep to meet one | `standards` |
| A `chores` command | `chores` |
| CI, review, the gate | `forge` |
| CD, previews, releases | `deploy` |
| Cloudflare, Auth0 or GitHub settings, DNS, deployed resources | `infra` |
| Costs, free tiers, revenue | `cost` |
| The threat model, scans, advisories in several projects | `risk` |
| One project only, an advisory in its lockfile included | that project |

If nothing fits, the work needs a new owner: ask Jim which, and don't park
the file.

## Seeing the list

The list of issues is generated, never committed (a committed index would
conflict just like the old files):

```bash
mise run //:issues               # agent issues: user hazards, priority, backlog, then polish
mise run //:issues -- --human    # human tasks, oldest first
mise run //:issues -- --check    # validate every issue file (part of the audit)
```

The same script is `bash standards/scripts/issues.sh`. Pane's snapshot reads
the same files for its Work and Human issues pages.

## Issue file format

The file name is a short kebab-case slug of the issue, unique in its folder:
`issues/<slug>.md`, for example
`cahokia/issues/auth-003-playwright-test-home-page-never-shows.md`. Don't
number files: two PRs picking the same next number would clash.

The file starts with front matter, then the issue's text in Markdown:

```markdown
---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Review dashboard epic / Phase 1: read-only from the repo"
order: 30
added: 2026-11-26
---

Build the Work page: every `TODO` and `FIX` across the repo, filterable by
project, kind, priority or backlog, and tag.
```

| Field | Required | Values |
| --- | --- | --- |
| `kind` | yes | `todo` (work to do) or `fix` (something broken) |
| `priority` | yes | `user-hazard` (work it before everything: [what counts](#user-hazards-come-first)), `priority` (work it first of the rest), `backlog` or `polish` (work it last: [what counts](#polish-comes-last)) |
| `not_live` | no | why nobody can be harmed today, on a `fix` whose text names a [hazard to users](#user-hazards-come-first) |
| `added` | yes | the date it was added, `YYYY-MM-DD` |
| `tags` | no | `[agent-generated]` if an agent wrote it, `[agent-ignore]` if agents must not work it, or both |
| `epic` | no | the epic, and phase, it belongs to: `Epic` or `"Epic / Phase N: name"` |
| `order` | no | a whole number that orders the issues of one epic (use steps of 10 so an issue can go between two) |
| `blocked_by` | no | open issue files this one waits for: `[path, path]` |
| `replaced_by` | no | issue files of the planned migration that makes this one unnecessary: `[path, path]` |

Front matter is plain `key: value` lines. Quote a value that has a `:`, `#`
or quote in it. Links in the text are relative to the issue file, so a link
to the project's `docs/` is `../docs/...`.

### Notes and project lists

Prose that isn't one issue, such as an epic's goal, its plan link or what a
phase needs first, goes in the folder's `README.md` under a heading named
after the epic. `README.md` is never an issue.

Which projects come first is not in any README: Jim sets it in
[`genai/priorities.toml`](../../genai/priorities.toml)
([format](../../genai/docs/priorities.md), genai decision 0002).

## Which to-do comes first

Jim, 2026-12-26: "we need to introduce some kinda of sequencing into our
todos such that we do most valuable work first without churning on polish.
Some todos can be blocked by others." The same day: "if we have a plan to
migrate something to cloudflare worker and we have a security issue on
GitHub workflow, that we just do the migration rather than fix deprecated
plans."

Two fields say it, both naming issue files by path from the repo root, for
example `blocked_by: [forge/issues/deploys-2-keep-the-checked-bundle.md]`:

- **`blocked_by`**: this to-do can't start, or would be done twice, until
  those close. A human task (`issues/human/...`) can be named too.
- **`replaced_by`**: a planned migration removes what this to-do would fix.
  Work the migration, and delete this file in the PR that finishes it. Build
  no stopgap in the meantime.

`chores next-task` holds both kinds back, and gives what they wait for the
best place in the order of anything waiting for it, so a backlog migration
that would clear a `priority` fix is picked in that fix's place. A link counts only while the
file it names exists: closing a to-do deletes its file, which frees whatever
waited for it, so there are no links to clean up. When every file in
`replaced_by` is gone, the fix comes up again with a note to check what is
left and usually just delete it.

Use `replaced_by` only when the migration has a to-do and removes the whole
problem. If it removes part, narrow the text to what stays.

### User hazards come first

`user-hazard` is something wrong with a product people use now that can harm
them today: their data goes somewhere they weren't told about or didn't agree
to, someone else can reach their account or data, or the product tells them
something unsafe. User trust, privacy and safety come before everything else
([user-trust.md](user-trust.md)), so `chores next-task` picks these before any
other to-do in any project, whichever plane is ahead in the product share, and
gives the same place to whatever they wait for. A `low` project's user hazards
are picked too. A `hold` project's are not, so ask Jim.

Everything else about privacy, safety or security is `priority` or `backlog`:
a hazard in something that isn't live, a missing check, a document that is out
of date. When the hazard is gone, delete the file, or lower the level if some
work is left.

`mise run //:audit` fails (ISS-008) on a `fix` at another level whose text
names a hazard to users, such as "a real user's sign-in" or "without their
consent" (the list is in [hazard.rs](../../chores/src/hazard.rs)). If nobody
can be harmed today, say why in `not_live: "..."`. The check only knows those
words, so the level is still yours to judge.

Pane lists user hazards first on its TODOs and FIXes page, with the date each
was filed.

### Polish comes last

`polish` is work nobody would miss for a month: spacing, small wording,
tidying a page nobody is confused by, a rename, a refactor or a doc touch-up
with no bug behind it. `chores next-task` picks it only when no `priority` or
`backlog` to-do is left to pick in any project, whichever plane is ahead in
the product share. A more valuable to-do that waits for it (`blocked_by`)
lifts it into that to-do's place.

**Never call these polish**: accessibility, privacy, safety or security work,
and anything that is broken, or untrue, for the people who use it. If you
aren't sure, use `backlog`. When a polish to-do turns out to matter, change
its `priority`; when it is done along the way by other work, delete it.

Human tasks have no `polish` level: they stay `priority` or `backlog`.

### When to ask Jim

**Ask Jim instead of waiting** when users are at risk, or when the to-do is a
security gap open today and its migration is far off (`backlog`, or behind
other work that hasn't started). Leave the field out until he chooses.

`mise run //:audit` fails (ISS-007) on a link that isn't an issue file's
path, on a to-do that names itself, and on to-dos that wait for each other in
a loop.

## TODO Comment Conventions

When adding TODO comments in code, follow these conventions:

### Agent-Generated TODOs

Mark TODOs with `(agent-generated)` if created by an automated agent:

```rust
// TODO (agent-generated): Add validation for email format
```

### Agent-Ignore TODOs

Mark TODOs with `(agent-ignore)` if they should not be worked on by automated agents:

```rust
// TODO (agent-ignore): This requires manual architecture review
```

### Human TODOs

Tasks only a person can do go in `issues/human/`, never in a project's
`issues/` folder or a code comment. See [Human issues](#human-issues).

### Removing Completed TODOs

**Always remove** TODO and FIX comments when the work is completed, and
delete the issue file of a completed issue. Completed work should not leave
behind TODO markers.

## Finding Issues

When looking for work to do, check these in priority order:

1. **User hazards** (`priority: user-hazard`), in any project.
2. **Focus projects' `issues/`** with `priority: priority`: the projects
   with a `usage` percentage in `genai/priorities.toml`, highest first.
3. **Other `issues/` folders**, then backlog issues.
4. **Polish**, in the same project order, once nothing above is left.
5. **TODO/FIX comments in code** (skip items marked `(agent-ignore)`).

`chores next-task` picks in that order, after leaving out what waits for
another to-do ([Which to-do comes first](#which-to-do-comes-first)); `mise run //:issues` lists them in
it apart from the focus projects, which you pick out by path. Within an epic, work the phases and
`order` in order.

## Searching for References

When documenting files that need updates or searching for related code:

### For Code Files

Use `grep` to search non-markdown files, excluding build artifacts:

```bash
grep -r "pattern" --exclude-dir=.git --exclude-dir=target
```

### For Documentation

Use `grep` to search markdown files specifically:

```bash
grep -r "pattern" --include="*.md"
```

### For Dependencies

Find Cargo.toml files that reference a specific dependency:

```bash
find . -name "Cargo.toml" -exec grep -l "pattern" {} \;
```

**Important**: Always verify if metadata (like a `[package.metadata.*]` table) is just configuration vs actual dependencies.

## Creating New Issues

When creating issues that are too complex to tackle immediately:

1. Break the issue into smaller, manageable tasks.
2. Write one issue file per task in the owning project's `issues/` folder.
3. Tag new issues `[agent-generated]` if created by an agent.
4. Give the tasks of a multi-phase epic the same `epic` (with the phase) and
   an `order`, and put the epic's notes in the folder's `README.md`.
5. Look for a planned migration that already covers it. If there is one,
   add what is missing to that migration, or name it in `replaced_by`.

## Working on Issues

When working on an issue:

1. **Check the project's status** - Do not work on issues in a project with `status = "hold"` in `genai/priorities.toml`, and in a `status = "low"` one only on priority fixes and user hazards
2. **Check for a planned migration** - If a plan or to-do retires what you are about to fix, work that instead ([Which to-do comes first](#which-to-do-comes-first))
3. **Start with tests** - Use Test-Driven Development when possible
4. **Make minimal changes** - Only change what's necessary to fix the issue
5. **Update documentation** - Update relevant docs for your changes
6. **Add out-of-scope issues** - If you find improvements that are out of scope, add an issue file (or a `TODO (agent-generated)` comment next to the code)
7. **Close the issue** - Delete its issue file (and any TODO/FIX comment) in the PR that does the work, and any to-do it replaces

## Best Practices

1. **Be specific** - Write clear, actionable issues that explain what needs to be done
2. **Link to context** - Reference related issues, PRs, or documentation when helpful
3. **Prioritize appropriately** - Use `user-hazard` when someone using a live product can be harmed today, `priority` for important work, `backlog` for the rest, `polish` for work nobody would miss for a month
4. **Keep issues up-to-date** - Delete completed or obsolete issue files
5. **One issue per file** - Never list several tasks in one issue file

## Human issues

Some tasks only a person can do: anything in a vendor dashboard (Auth0,
Cloudflare, PostHog), creating an account or a secret, payment and billing
checks, and sign-offs an agent may not give itself. Agents can't do these, so
they must reach Jim rather than sit in a project's issues or a chat thread
(decision [0002](decisions/0002-human-issues.md)).

### Where they live

- **One file per task** in the root [`issues/human/`](../../issues/human/):

  ```markdown
  ---
  id: HUM-4JJG
  project: infra
  added: 2026-11-27
  unblocks: "IaC applies on main (decision 0007)"
  runbook: standards/docs/runbooks/tofu-state-passwords.md
  ---

  ## Requirement

  Make two long random passwords for the OpenTofu state Worker and add
  them as GitHub secrets.

  ## Why it can't be automated

  Nothing in automation can make a secret yet without its value passing
  through git, a log or state.

  ## Runbook

  [Make the OpenTofu state passwords](../../standards/docs/runbooks/tofu-state-passwords.md)
  ```

  Every human task has these three sections (Jim, 2026-11-27: "document
  the requirement, why it can't be automated and create a run book. Link
  the run book in the task"):
  - **Requirement**: what to do, where, and what it unblocks.
  - **Why it can't be automated**: the reason no workflow or agent can do
    it (no API, a signed-in account, a first credential, a sign-off, a
    delete). If a bootstrap credential could make it, put it in the
    token-minting workflow instead of here.
  - **Runbook**: a link to its runbook in
    [`standards/docs/runbooks/`](runbooks/README.md), the step-by-step
    page (permissions, steps, where secrets go, how to verify, cost). Add
    the runbook in the same PR, or link an existing one. Runbooks stay
    after the task is done, so a rebuild can follow them.

  Front matter: `id` (required) is the task's short ID, `project`
  (optional) is the top-level project the task is for (`sparkhill`,
  never `sparkhill/blue_eel`), so pane shows the task when Jim picks
  that project or its plane, `added` (required) says when, `runbook`
  (required) is the runbook's path from the repo root, `unblocks` what
  it unblocks, `priority: backlog` (optional) marks a low-priority task,
  listed after the rest, `blocked: "<what it waits on>"` (optional)
  marks a task Jim can't do yet, listed after those, and `hold: "<why>"`
  (optional) marks a task Jim has chosen to put off, such as one that
  costs money he isn't spending yet, listed last. A task on hold stays
  in `issues/human/` and in pane, but the digest doesn't ask Jim to do
  it; remove the `hold` line when he picks it back up (Jim, 2026-12-19:
  "I don't want to spend the money to transfer just yet, but I also want
  to keep the human task out there"). `kind` isn't used here.

  Pick the `project` that needs the task done: the product for its store
  account, review or test, and the project that owns the account, secret or
  setting for the rest (`forge` for GitHub, `infra` for DNS). Leave it out
  only when the task is about the whole repo; pane then shows it as
  Repo-wide, in the dev plane.

  **IDs** (Jim, 2026-12-08: "we need to put IDs on each human task so I
  can reference them when reporting back"): `HUM-` and four Crockford
  base32 characters, such as `HUM-4JJG`. The ID is a hash of the file's
  slug, not a counter, so two PRs adding tasks at once never collide on a
  shared number or file; `chores new-human-task` writes it, and `chores
  human-ids` lists every task by ID (`--write` adds missing ones, trying
  the next hash when one is taken). It is written once and kept, so
  renaming the file doesn't change it. Show the ID wherever a task reaches
  Jim (the digest, pane, a thread), and when he names one, find its file
  with `chores human-ids`.

  `mise run //:audit` fails (ISS-003) if an issue elsewhere is tagged
  `human`, (ISS-004) if a human task lacks one of the three sections or
  its `runbook` field, or the runbook file doesn't exist, and (ISS-005)
  if its `id` is missing, malformed or used by another task, its
  `project` isn't a top-level project, its `priority` isn't `priority`
  or `backlog`, or its `blocked` or `hold` is empty.
- **PRs that need a person** get the `needs-human` label instead (see
  [pull-requests.md](pull-requests.md)). They are not copied into a file;
  the digest reads the label.
- **Questions in chat.** An agent that is blocked on something only Jim can
  do adds a human issue file in its PR as well as asking in its thread, so
  the task survives the thread. A plain question Jim can answer in words
  stays in the thread.

### How they reach Jim

A weekly scheduled task in the Claude project runs the
[`human-issues-digest`](../../.agents/skills/human-issues-digest/SKILL.md)
skill. It posts one message listing the open human issues and the open
`needs-human` PRs, oldest first, with what each one unblocks and what was
added since the last digest. It also adds a `settings-check-<setting>.md` task for
each setting made by hand that is due for Jim to look at, from
`standards/settings.toml` (see "Human checks" in [evals.md](evals.md#human-checks)).

### Closing one

Do the task, then delete its file in a PR (an agent will do this when told a
task is done). Keep its runbook: mark it done with the date, and fix any
step that turned out different on the day. If the task unblocks an agent issue, that issue becomes
workable as usual.

## Open PRs from before the change

A PR opened before decision 0006 that edits an old `ISSUES.md` or
`HUMAN_ISSUES.md` gets a modify/delete conflict once it merges `main`.
Resolve it by deleting the old file again (`git rm`) and writing each line
the PR added as an issue file, and deleting the issue file of each line the
PR removed.
