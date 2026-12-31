# 0054: One file per requirement

- Status: Proposed
- Date: 2026-12-22
- Decided by: Jim (asked for it; layout proposed by the implementing agent)
- Asked by: Jim, 2026-12-22: "Maybe we make requirements their own files
  as well, so we can track updates to the requirement and not have as
  many requirement conflicts."
- Supersedes: the one-file layout of `<project>/docs/requirements.md` in
  [evals.md](../evals.md#requirements). The fields, IDs, priorities,
  retirement rule and Jim's approval of every requirement change stay.
- Follows: [0006](0006-one-file-per-issue.md) (one file per issue) and the
  "Small files, so parallel PRs don't collide" rule in
  [AGENTS.md](../../../AGENTS.md).

## Context

Each project keeps all its requirements in one file,
`<project>/docs/requirements.md`, one `## <PREFIX>-<nnn>: <title>` section
each ([evals.md](../evals.md#requirements)). On 2026-12-22, 18 projects had
206 requirements in these files, from 4 in `reliability` to 36 in
`luggage`.

Two problems come from the single file:

- **Parallel PRs collide.** Since 2026-11-25, 105 commits on `main`
  changed a requirements file; Bear Down's had 29 and Spark Hill's 22.
  Threads add requirements at the end of the same file, so two PRs that
  each add one requirement touch the same lines, and the gate refuses the
  second until an agent merges `main` into it. Each re-merge of a
  requirement PR also needs Jim to approve it again, because a requirement
  change always waits for him.
- **A requirement has no history of its own.** `git log` on the file
  mixes every requirement's changes, so seeing how one promise changed
  means reading every diff of the file. Pane can link to the file, not to
  the requirement.

The readers of the current file are in Rust and in path rules:
`evals/model` (parser), `evals/cli` (`check`, `run`, `drill`,
`human_checks`), `pane/model` and `pane/web` (requirements page, signals),
`chores` (PR badges, wrapped checks), `forge/reviewer` and `forge/merger`
(which paths need Jim), `forge/reviewers.toml`, `standards/reviewers.toml`,
`jimhillr/model` (domain), `standards/scripts/affected.sh`, the
`open-pull-request` skill and 17 docs.

Options considered:

- **`merge=union` for `requirements.md`.** Rejected for the same reason
  as in 0006: the gate's merge does not honour it, and blindly keeping
  both sides can bring back text one side changed.
- **One file per project, sorted by ID.** Two PRs adding the next ID
  still touch the same lines at the end.
- **One file per requirement, named by a slug.** No collision on add, but
  two PRs could pick the same next ID in differently named files, and
  only the evals check after landing would notice.
- **One file per requirement, named by its ID.** Adding and changing
  requirements never touch a shared file, and two PRs that picked the
  same ID add the same path, which git and the gate refuse before it
  lands.

## Decision

1. **Every requirement is one Markdown file** at
   `<project>/docs/requirements/<ID>.md`, named by its ID exactly, such as
   `sparkhill/docs/requirements/SPRK-001.md`. The upper-case name lets a
   search for `SPRK-001` find the file.
2. **Format.** `key: value` front matter, like issue files, then a
   heading and two sections:

   ```markdown
   ---
   priority: must
   added: 2026-11-27
   ---

   # COOK-001: A recipe is easy to cook from on a phone

   ## Why

   Jim cooks from his phone, one hand free.

   ## Accept

   - No sideways scrolling at 375 px wide.
   - Body text at least 16 px.
   ```

   - `priority` (`must`, `should` or `could`) and `added` (the date it was
     first written) are required.
   - A retired requirement adds `retired: <yyyy-mm-dd>` and
     `retired_why: <why>`. It keeps its file; files are never deleted and
     IDs are never reused, as today.
   - The heading is `# <ID>: <title>` and its ID must match the file
     name. `## Why` and `## Accept` are required, in that order; an
     optional `## Notes` may follow. No other headings and no code
     blocks. `Accept` may now use paragraphs and lists, since it no longer
     has to fit in one list item.
3. **Notes that are not one requirement** (what the project is, where the
   requirements came from) go in `<project>/docs/requirements/README.md`.
   It has no requirements in it and is not parsed.
4. **No committed index.** `evals list <project>` and pane's Requirements
   page show the list, generated from the folder.
5. **New IDs** come from `evals requirements new <project> --title ...`,
   which takes the highest ID on `main` plus one and writes the file. If
   another PR lands the same ID first, the gate refuses the second as an
   add/add conflict, and its thread renames the file to the next free ID.
6. **History** is `git log --follow <project>/docs/requirements/<ID>.md`.
   Pane links each requirement to its file and its history.
7. **Jim still approves every requirement change.** Every path under
   `*/docs/requirements/` (the README included) counts as a requirement
   change wherever `*/docs/requirements.md` does today: the
   `needs-human` label, the reviewer and merger rules, the Requirements
   PR badge and the evals wrapped check. The path rules change, and land,
   before any project moves.
8. **The move is mechanical and checked.** `evals requirements split
   <project>` writes the files from the old file and fails unless the
   files parse back to exactly the same requirements (ID, title,
   priority, why, accept, status). `added` is the day of the commit that first
   wrote each heading, read from the file's history (`git blame`, as 0006
   used, gives a requirement with a new title the day of the new title). A split PR changes no requirement
   text, and its description shows the check's output so Jim can approve
   it without rereading every requirement.
9. **Rust only.** The parser, the split and the new commands are in the
   `evals` crates; the path rules are in the existing Rust crates and TOML
   files. `standards/scripts/affected.sh` gets the new path in place, and
   its move to Rust stays with its own to-do.
10. **One layout per project, then one layout.** During the move the
    readers accept either layout, and `evals check` fails a project that
    has both. Once every project has moved, the old reader is removed and
    a new EVL rule fails any `docs/requirements.md`, as ISS-001 does for
    `ISSUES.md`.

## Migration

Each step is a to-do in [evals/issues/](../../../evals/issues/), epic
"Requirements one file each", in this order:

1. Done 2026-12-30: parser, `evals check`/`run`/`drill`/`human_checks` and pane read the
   folder layout as well as the old one; `evals requirements split` and
   `evals requirements new`; the format in evals.md and naming.md.
2. [requirements-folder-path-rules](../../../evals/issues/requirements-folder-path-rules.md):
   every path rule that treats a requirements file as Jim's (item 7)
   also matches the folder. Can run beside step 1; both land before step 3.
3. [requirements-split-pilot](../../../evals/issues/requirements-split-pilot.md):
   split Cookbook (14 requirements) and check pane, the PR badge and the
   `needs-human` label on the real PR.
4. [requirements-split-products](../../../evals/issues/requirements-split-products.md):
   split Bear Down, Spark Hill, Pane and Luggage (95 requirements, about
   100 paths with READMEs and deletions) in one PR.
5. [requirements-split-rest](../../../evals/issues/requirements-split-rest.md):
   split the other 13 projects (97 requirements, about 125 paths) in one
   PR.

   Two PRs, not one, because the gate makes one GitHub read per new file
   when GitLab lacks the branch, and about 225 paths would pass its 250
   subrequests a run ([forge/merger](../../../forge/merger/README.md)).
   Each runs when no open PR changes one of its projects'
   `docs/requirements.md`; if one lands first, the thread re-runs the
   split on the new `main` instead of resolving conflicts.
6. [requirements-old-file-retired](../../../evals/issues/requirements-old-file-retired.md):
   remove the old reader and fail any `docs/requirements.md`.

This PR moves no requirement. Spark Hill's PR
[#1902](https://github.com/jimhillr/monorepo/pull/1902) was changing its
requirements while this was written; step 4 picks Spark Hill up.

## Consequences

- Two PRs that add or change different requirements no longer conflict.
  Two PRs changing the same requirement still do, as they should, and Jim
  approves each requirement PR once instead of again after every re-merge.
- Each requirement has its own history, and a PR's file list says which
  requirements it changes.
- Reading a project's requirements in the repo means opening a folder or
  pane instead of one long file; `evals list` gives the long view.
- Open PRs that edit an old `requirements.md` when steps 3 to 5 land get a
  modify/delete conflict; their threads re-apply the change to the new
  file (the same fix 0006 used for issues).

## Cost at scale

Requirements are small text files in git, read by `evals check` on PRs
that touch them and by pane's snapshot. Nothing here is a new vendor or
service.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (18 projects, 206 requirements) | $0: files in git, read by existing CI jobs | The gate's 250 subrequests a run, which needs about one GitHub read per new file: the move is split into PRs of at most about 125 paths. `evals check` reads 206 small files instead of 18, a few milliseconds | About 6 threads, one per to-do. Saves the re-merge thread, and Jim's second approval, each time two requirement PRs for one project overlap, which happened on Bear Down and Spark Hill most weeks in December |
| 5x (90 projects, about 1,000 requirements) | $0 | None near: new projects start in the folder layout, so no split; about 1,000 small files in the tree | None beyond the 6 threads; `evals requirements new` keeps adding a requirement to one command |
| 100x (1,800 projects, about 20,000 requirements) | $0 | Pane's snapshot holds the same text as today, so its size does not change; `evals check` reads about 20,000 files, under a second. A repo-wide change to the format would touch 20,000 files and need splitting across PRs under the gate's file limit | None beyond the 6 threads; format changes go through `evals requirements` commands, not hand edits |
