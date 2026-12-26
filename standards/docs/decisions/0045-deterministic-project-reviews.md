# 0045. Project reviews: a deterministic weekly facts report, and an AI check only on request

- Status: Proposed (needs Jim's approval on its PR)
- Date: 2026-12-15
- Asked by: Jim, 2026-12-15: "Is the weekly review a claude job? I'd
  like to rethink that. Not sure how it's possible to have AI do a review
  as a regular job, but let's think about it", then: "Let's do as much
  deterministic work as possible and then only have AI do a check upon
  request. In the review section, create a copyable prompt for AI once
  the deterministic bit is done."
- Builds on: [operate 0003](../../../operate/docs/decisions/0003-job-engine.md)
  (the job engine; agents never run a deterministic job),
  [pane 0002](../../../pane/docs/decisions/0002-scorecards.md)
  (scorecards and their values),
  [decision 0025](0025-review-deck-demo-videos.md) (review decks and demos)
- Replaces: the "Weekly deep project review" Claude scheduled task
  ([its doc](../scheduled-tasks/deep-project-review.md)), turned off
  2026-12-15

## Context

Since 2026-11-26 the weekly review has been a Claude scheduled task: each
Monday a fresh agent session picks the project that has gone longest
without a review, reads it, runs it, writes a Marp deck and opens a PR.
That breaks operate 0003: most of what a deck says (how old the to-dos
are, when the project last changed, which checks fail, what it costs)
follows from the repository and the job runs, so it should come from
code that gives the same answer for the same inputs. An agent gathering
those facts can miss one, get one wrong, or word it differently each
week, and it spends credits every week whether or not anyone reads the
deck. Only the judgment (what is stuck, what to do next) needs an AI.

## Decision

1. **A deterministic facts report, for every project, every week.** A
   new `chores review-facts` command (one module, its own subcommand)
   reads the repository and writes, per project,
   `docs/reviews/facts/<project>.md` and `<project>.json`: the same
   facts in the same order every run, each with its source and the
   commit it was read at. It replaces the weekly rotation: facts are
   cheap, so every project gets them every week. The sections:

   | Section | Facts | Source |
   | --- | --- | --- |
   | Identity | plane, kind, phase, product or not, hold status | `docs/project.toml`, `genai/priorities.toml` |
   | Activity | last change, commits in 7, 30 and 90 days, paths changed most | git history of the project's folder |
   | Work | open to-dos and fixes by priority and epic, the oldest, human tasks that name it | `issues/`, root `issues/human/` |
   | Pull requests | open PRs touching the project, age, draft or ready | the forge's read API (forge use only) |
   | Health | scorecard lights and values, eval results, quality ratchet counts | pane's scorecard API (pane 0002), the evals data branch, `docs/quality.toml` |
   | Cost | declared vendors and free-tier headroom, actual spend | `docs/cost.toml`, the financial ledger |
   | Live | deployed commit and how far behind `main`, health endpoints | one `GET /version.json` and `/healthz` per site (a probe, never load: PERF-201) |
   | Docs | user guide, README, AGENTS.md present; decisions and plans count | the project's files |
   | Last review | date, sign-off verdict, feedback items still open | `docs/reviews/`, `signoffs/` |

   Scorecards are not recomputed here: the report reads their values
   from pane (pane 0002) and shows "not yet measured" until a
   scorecard exists, so this design adds no second copy of them.

2. **Flags, by rule, not by judgment.** The report ends with a
   `## Flags` list, each flag a fixed rule with a threshold in
   `docs/reviews/flags.toml` (for example: no change in 30 days while
   `building`; a to-do older than 60 days; a PR open more than 7 days; a
   red scorecard or failing eval; the live site more than 3 days behind
   `main`; no user guide). Changing a threshold is a reviewed PR like
   any rule. A project with no flags reads "Nothing flagged".

3. **It runs on the job engine.** A job file,
   `standards/jobs/weekly-project-review.toml`, runs the command every
   Monday at 6:36 New York on the job engine (operate 0003), reading
   files through the forge's read API so it needs no git binary. Each
   run commits the changed reports as one generated change, auto-
   approved under [forge 0010](../../../forge/docs/decisions/0010-generated-changes.md),
   and leaves its run record. It tells Jim nothing unless a flag is new
   since last week. Until the engine runs it, an agent or a person runs
   the same command on request; nothing schedules it on a forge or in
   Claude.

4. **What the report never holds.** No secret value, no end-user data
   (counts only: no feedback text, names or emails), and while the
   repository is public, no risk-domain scorecard value (pane 0002 point
   5); pane shows those live instead.

5. **Pane shows the report with a copyable AI prompt.** Pane's Reviews
   page lists every project's latest facts report, its flags first, and
   each report page has a **Copy AI check prompt** button. The prompt is
   built from a template in the repo, `docs/reviews/check-prompt.md`, by
   filling in the report, so it is the same text whoever copies it and
   works pasted into any AI, with or without repository access:

   ```text
   You are checking the weekly facts report for <project> in the
   jimhillr monorepo, read at commit <sha> on <date>.

   1. Check each fact against its source (paths are relative to the
      repository root). List any fact that is wrong or missing, with
      the evidence.
   2. Using only these facts and what you verified, say in at most 10
      bullets what is stuck, what is at hazard for its users, and the
      three most useful next steps, each tied to a fact or flag.
   3. If you can write to the repository, file each next step as an
      issue file with the write-issue skill and add your check as
      docs/reviews/<date>-<project>/check.md in one draft PR, following
      AGENTS.md. Otherwise answer in chat only.

   <the facts report, in full>
   ```

   Pane only shows and copies the prompt; it never sends it anywhere and
   never links to a forge (AGENTS.md). Jim chooses the AI and when.

6. **AI runs only on request.** A check (point 5) or a full deep
   review deck, now written from the facts report first (the
   [`deep-project-review`](../../../.agents/skills/deep-project-review/SKILL.md)
   skill), happens only when Jim asks or pastes the prompt. Nothing
   schedules an agent review. The rotation table in
   [`docs/reviews/README.md`](../../../docs/reviews/README.md) becomes
   the log of AI checks and decks; promotion reviews and sign-offs are
   unchanged.

7. **The weekly human issues digest goes too.** Jim, 2026-12-15:
   "What's the weekly human digest? That seems unnecessary right, since
   we have pane doing that now?" It was an agent reading files on a
   schedule to tell Jim what pane already shows (human issues, the
   resource sweep's orphans). Its Claude task is gone (switched off
   since 2026-11-28) and its doc is deleted; the
   [`human-issues-digest`](../../../.agents/skills/human-issues-digest/SKILL.md)
   skill runs only when asked. The one thing pane doesn't show yet,
   settings re-checks that are due, is a pane to-do
   ([settings-checks-due](../../../pane/issues/settings-checks-due.md)).
   This amends [decision 0002](0002-human-issues.md)'s weekly digest.

## Phases

Each phase is an issue file, epic "Deterministic reviews":

1. [chores: the `review-facts` command](../../../chores/issues/review-facts-command.md):
   report format, flags file, Markdown and JSON output, fixture tests.
2. [The weekly job](../../../chores/issues/weekly-project-review-job.md) on the
   job engine, once [operate's job engine Worker](../../../operate/issues/job-engine-worker.md)
   runs jobs.
3. [Pane: facts and the copyable prompt](../../../pane/issues/reviews-facts-and-ai-prompt.md)
   on the Reviews page, with the prompt template.
4. [Retire the agent task](../../../chores/issues/retire-weekly-review-agent-task.md):
   point the deep review skill at the facts report and delete the
   Claude scheduled task and its doc.

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (about 30 projects) | $0: one job a week on the free job engine | Forge read API: about 10 requests a project, about 300 a week, far under 5,000 an hour | Build: about 4 PRs once. Weekly: none, down from one agent review session a week; a check costs one session only when Jim asks |
| 5x (about 150 projects) | $0 | About 1,500 forge reads a week; Workflow steps of 10 ms CPU, one project a step | Same; more projects add no agent work |
| 100x (about 3,000 projects) | $0 to $5 (Workers Paid only if the engine passes its free limits for other reasons) | Forge reads (about 30,000 a week): spread the run over the 7 days, one-seventh a day | Same; one PR to shard the run |

## Downsides

- No weekly human-readable narrative unless Jim asks for a check; flags
  only catch what a rule names, so a new kind of trouble goes unseen
  until someone writes its rule.
- Until the job engine runs jobs (operate 0003 phase 2), there is no
  weekly report at all; reports appear only when someone runs the
  command.
- Thresholds in `flags.toml` will need tuning, and a noisy flag teaches
  people to ignore the list.
- A weekly generated commit for every changed report adds history to
  the repository; reports are small text, so this stays modest.

## Revisit

- If Jim finds himself pasting the prompt every week for the same
  projects, consider a narrow on-flag check for those projects only.
- When the repository is private on every forge, fold the risk-domain
  values into the committed report.
