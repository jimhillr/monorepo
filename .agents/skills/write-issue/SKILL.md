---
name: write-issue
description: Write an issue file (a TODO or FIX in an issues/ folder) or a human task with its runbook in this monorepo, using the chores command so the format and the audit are right the first time. Use whenever you record new work, split an issue into phases, or ask Jim for something only a person can do.
---

# Write an issue

Issues are one Markdown file each (`standards/docs/issue-management.md`).
The `chores` commands write the front matter, tags, date and sections, so
you only decide what the issue says and where it goes. Run them from the
repo root; cargo is in every sandbox.

```bash
c() { cargo run --quiet --manifest-path chores/Cargo.toml -- "$@"; }
```

## An agent issue

```bash
c new-issue --folder <the owning project or sub-project> \
  --slug <short-kebab-slug> --kind todo|fix --priority user-hazard|priority|backlog|polish \
  [--epic "<Epic> / Phase <n>: <name>" --order <10, 20, ...>] [--ignore] \
  [--blocked-by <issue file>] [--replaced-by <issue file>] \
  --text "<what to do and why, with links relative to the issue file>"
```

Your judgment:

- **Where:** the project's own folder (`cookbook`, `cahokia/web`).
  Work across projects goes to the one whose rule, command or workflow it
  changes (`standards/docs/issue-management.md`, "Which project owns an
  issue"); the root folder fails the audit (ISS-006). Never a project with `status = "hold"` in
  `genai/priorities.toml` unless Jim asked.
- **Priority:** `user-hazard` when someone using a live product can be
  harmed today (`standards/docs/issue-management.md`, "User hazards come
  first"). If the text of a fix names such a hazard but nobody can meet it
  yet, say why with `--not-live`. `priority` only for work that should come before the
  project's other issues; most new findings are `backlog`. Use
  `polish` for work nobody would miss for a month (spacing, small wording, a
  refactor with no bug behind it), never for accessibility, privacy, safety
  or security (`standards/docs/issue-management.md`, "Polish comes last").
- **Order:** search the open issues for a planned migration that removes the
  problem. If one does, name it with `--replaced-by`; if this waits for
  another to-do, `--blocked-by` (`standards/docs/issue-management.md`,
  "Which to-do comes first").
- **Text:** one task, specific enough to start without asking: the file
  or behaviour, what done looks like, and a link to the plan, review or
  decision behind it. Links are relative to the issue file
  (`../docs/...`, `../../standards/docs/...`).
- **Epics:** phases of one piece of work share `--epic` and step `--order`
  by 10. The epic's notes (goal, plan link, what a phase needs first) go
  under a heading named after the epic in the folder's `README.md`.

## A task only a person can do

Only for a dashboard, an account, a first secret, billing or a sign-off.
A credential automation could make belongs in `infra/docs/secrets.toml`
instead (AGENTS.md).

```bash
c new-human-task --slug <short-kebab-slug> --title "<the task in plain words>" \
  --requirement "<what to do, where, and what it unblocks>" \
  --why "<why no workflow or agent can do it>" \
  [--project <top-level project>] [--unblocks "<what it unblocks>"] [--runbook <existing runbook name>]
```

It writes `issues/human/<slug>.md` with its `HUM-XXXX` ID (ISS-005) and the
three sections the audit needs (ISS-004), and prints the ID. Give
`--project` unless the task is about the whole repo, so pane shows it with
its project (`standards/docs/issue-management.md`, "Human issues"). Add
`priority: backlog` to its front matter by hand only when Jim says it is
low priority. Unless `--runbook` names an existing runbook, it also starts
`standards/docs/runbooks/<slug>.md` from `TEMPLATE.md`; fill in every
section (kind, time, cost, steps, where secrets go, verify, undo) before you
commit. Also ask Jim in your thread, naming the task by its ID, so he hears
about it before the weekly digest.

## Then

Commit the files with the PR they belong to. The hooks run the audit
(`issues.sh --check`); if it still reports something, fix the file by hand.
To close an issue, delete its file in the PR that does the work.
