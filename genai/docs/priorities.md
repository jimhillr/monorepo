# Work priorities: `genai/priorities.toml`

Jim's priorities for agent effort live in one file,
[genai/priorities.toml](../priorities.toml). It says how the week's Claude
usage splits between product work and other work, and how much of each half
each project gets. It replaced the `# Priority Projects` and `# On Hold
Projects` lists in [issues/README.md](../../issues/README.md).

Rule: [genai decision 0002](decisions/0002-work-prioritization.md). Plan:
[work prioritization](plans/2026-12-work-prioritization.md). The weekly
credit pacer ([genai decision 0001](decisions/0001-weekly-credit-pacing.md))
decides **how many** threads start; this file decides **which** work they
take.

## Format

```toml
updated = 2026-12-08     # when Jim last changed it
review_by = 2026-12-22   # after this, ask Jim to confirm or change it

[split]
product = 50             # % of usage for product work; other work gets 100 - product

[spikes]                 # % of usage for spikes, inside each half's cap
product = 5
other = 5

[[project]]
name = "bear_down"       # a top-level folder
usage = 20               # % of ALL usage, from its half
note = "Why, with who said it and when"

[[project]]
name = "homer"
status = "low"
until = 2026-12-31       # optional: after this day the entry no longer applies
```

Each `[[project]]` sets either `usage` (1 to 100) or `status` (`low` or
`hold`), never both. Optional keys: `until` (a day after which the project
is `active` again, so a short-term priority expires by itself),
`max_threads` (threads at once, default 2; used from phase 2) and `note`.
Unknown keys fail the check. Which half a project is in comes from its
plane (`docs/project.toml`, or decision 0019's product list until every
project has one); the root folder (`repo`) is other work, and holds no issues of its own (ISS-006).

## Statuses

| Status | How it is set | New work | Fixes | Spikes | Usage target |
| --- | --- | --- | --- | --- | --- |
| `focus` | `usage = N` | yes, first | yes | yes | N% |
| `active` | not listed, or `until` passed | yes | yes | yes | an even share of its half's unallocated %, if it has issues |
| `low` | `status = "low"` | no; in-flight PRs finish | `priority` fixes and user hazards only | yes | 0 |
| `hold` | `status = "hold"` | no | no | no | 0 |

`chores next-task` (phase 1) works user hazards first, in any project that
isn't held ([User hazards come first](../../standards/docs/issue-management.md#user-hazards-come-first)), then focus projects, highest `usage`
first, leaves `polish` to-dos until every project's other work is done,
skips `hold` projects, and takes only `kind: fix` issues with
`priority: priority`, or user hazards, from `low` ones. It holds back a to-do that waits for
another one or that a planned migration replaces, and lifts what it waits for
([Which to-do comes first](../../standards/docs/issue-management.md#which-to-do-comes-first)). Picking by the gap between target
and actual, spikes and the thread cap come in phase 2. The audit exempts
`hold` projects from DOC and LIN checks (`standards/scripts/project-check.sh`).

## The caps

The usage of every product project plus `[spikes] product` may not exceed
`[split] product`, and the usage of every other project plus `[spikes]
other` may not exceed `100 - product`. What a half leaves over is shared
evenly by its active projects that have workable issues.

`chores priorities --check` checks this in `mise run //:audit` (PRI-001
errors: values out of range, both or neither of `usage` and `status`, an
unknown status, a name listed twice, a half over its cap; PRI-002
warnings: `review_by` or an `until` passed, a name that is not a folder
yet).

## Reading it

```bash
cargo run --quiet --manifest-path chores/Cargo.toml -- priorities
cargo run --quiet --manifest-path chores/Cargo.toml -- priorities --working bear_down,cookbook,repo --json
```

One table per half: each project's status, usage target, actual share
(the mean of its share of the threads working now and of the PRs merged on
`main` in the last 7 days), threads working against its cap, workable
issue files, and weeks to finish (issues / (threads a week x target), at
60 threads a week by default). It is a floor: it counts only work already
written as issue files, one thread each, and assumes every thread lands.
Pane's Priorities page (phase 3) reads `--json`.

## Who changes it

Jim. He says it in chat ("Bear Down to 25% this week") and the coordinator
opens a one-file PR editing the file that quotes his message and links it,
then asks him to approve it. Or he edits it on
pane's Priorities page: a status and a usage slider per project, each
half checked against its cap as he drags, then "Copy the request" for the
chat, and an agent opens the PR (next, pane opens it itself with its own
GitHub App:
[pane/issues/priorities-page-edit.md](../../pane/issues/priorities-page-edit.md)).
Pane writes the whole file (`pane/model/src/priorities.rs`), so its
comments are regenerated: keep reasons in each entry's `note`.
The file is a protected path: the reviewer account never approves a change to it, so only a human approval lands it and no agent
can reprioritize itself. Keep `updated`, `review_by` and each `note`
current, with who asked and when.
