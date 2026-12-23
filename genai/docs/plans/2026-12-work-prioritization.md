# Plan: a work prioritization framework that pane shows

- Status: Approved by Jim (PR 1210 approved, 2026-12-05 21:42 UTC)
- Date: 2026-12-05
- Owner: `genai` (it owns how agent effort is spent; [genai/AGENTS.md](../../AGENTS.md))
- Decision: [genai decision 0002](../decisions/0002-work-prioritization.md)
- Works with: the weekly credit pacer ([genai decision 0001](../decisions/0001-weekly-credit-pacing.md)), `chores next-task` ([chores/src/next_task.rs](../../../chores/src/next_task.rs)), the issue format ([decision 0006](../../../standards/docs/decisions/0006-one-file-per-issue.md), [issue-management.md](../../../standards/docs/issue-management.md)), the product share rule ([decision 0013](../../../standards/docs/decisions/0013-credit-window-scheduler.md#product-share-2026-11-28)), pane's edit PRs ([pane plan](../../../pane/docs/plans/2026-11-review-dashboard.md))

## Goal

Jim, 2026-12-05: "I think we also need to design some work prioritization
framework that is surfaced by pane. We have a ton of work and the 50/50
heuristic and the informal priorities I have been presenting are good, but
I'd like to think about some formal way to ensure the most important work
is being built by our agents. This will always be imperfect and a good
balance of working multi-threaded on multi projects while also putting the
most effort into the highest priority is what we are looking for. Also
doing some design work or spikes on lower priority might make sense."

So the framework must:

1. Keep half of agent effort on product work and half on other work
   (Jim, 2026-12-05: "The prioritization should also include something
   around 50/50 split for product work versus other work."). This is the
   first cut every pick makes.
2. Inside each half, put the most agent effort on what Jim ranks highest,
   as a percentage of usage he sets per project (Jim, 2026-12-05: "let me
   decided what percentage of usage to use capping the total at 50% for
   product and 50% for other").
3. Still run several threads across several projects at once, without
   piling threads onto one project until they collide.
4. Leave a small, deliberate budget for spikes and design work on
   lower-priority projects.
5. Let Jim set and change priorities in one place, ideally one tap in
   pane, and show him in pane how much work is outstanding per project,
   how many weeks of Claude usage it would take to finish, and whether
   effort actually follows his percentages.
6. Stay imperfect on purpose: cheap, explainable, and easy to override.

## What exists today

| Piece | What it does | Gap |
| --- | --- | --- |
| `# Priority Projects` / `# On Hold Projects` in [issues/README.md](../../../issues/README.md) | Ordered list; next-task works listed projects first, never picks on-hold ones | Strict order, not shares: project #1 can take every thread, #6 none. Out of date (Bear Down is not on it; homer and controlled_chaos are, though Jim deprioritized them) |
| Issue front matter: `kind`, `priority` (`priority`/`backlog`), `epic`, `order` | Orders work inside a project | Fine as is; says nothing about which project |
| `chores next-task` product share | Prefers product issues while products are under 50% of working threads + last week's merges | Balances two sides only; inside each side it is still strict list order |
| Weekly credit pacer ([genai decision 0001](../decisions/0001-weekly-credit-pacing.md)) | Decides **how many** threads to start | Not which ones; that is this plan |
| Jim's chat priorities ("Bear Down > Cookbook > Blue Eel today", "deprioritize Bogan, Controlled Chaos, homer") | The real signal | Lives in chat and Claude memory, so the coordinator relays it by hand and it goes stale |
| Agent actors ([decision 0036](../../../standards/docs/decisions/0036-audits-for-spare-credits.md)) | Spend spare credits on read-only audits | Separate budget; this plan doesn't change it |

## The framework in one picture

```mermaid
flowchart LR
  accTitle: How a thread slot is filled
  accDescr: The pacer says how many threads to start. Each slot first picks the half, product or other work, that is further below its 50/50 target. Inside that half it goes to an interrupt, then to the spike budget if it is under target, otherwise to the project furthest below its target share. Inside the project, the usual issue order picks the issue.
  pacer["Weekly pacer: n new threads"] --> slot["For each slot"]
  slot --> half["Half further below target: product or other work (50/50)"]
  half --> intr{"Interrupt waiting?"}
  intr -- yes --> fix["Take it: incident, red main, priority fix"]
  intr -- no --> spike{"Half's spike row under its usage %?"}
  spike -- yes --> sp["Spike on a low or active project"]
  spike -- no --> deficit["Project furthest below its usage %, under its thread cap"]
  deficit --> order["Usual order inside it: priority, epic, phase, order"]
```

The pacer owns **how much**; this framework owns **what**. Neither changes
the other's interface: the coordinator still passes `--working` to
`chores next-task`.

## 1. Where Jim's priorities live: `genai/priorities.toml`

One small file, owned by `genai`, that Jim (or pane on his behalf) edits.
Every number in it is a **percentage of the week's Claude usage**, the
unit the weekly pacer already spends:

```toml
# Jim's work priorities. Format and rules: genai/docs/priorities.md.
# Change it in chat ("Bear Down first this week") or on pane's Priorities page.
updated = 2026-12-05
review_by = 2026-12-19           # pane flags the file as stale after this

[split]                          # the first cut: product work vs other work
product = 50                     # % of usage; other work gets 100 - product (Jim, 2026-11-28 and 2026-12-05)

[spikes]                         # % of usage for spikes, counted inside each half's cap
product = 5
other = 5

[[project]]
name = "bear_down"
usage = 20                       # % of all usage, from the product half
note = "UI reskin first (Jim, 2026-12-04)"

[[project]]
name = "cookbook"
usage = 12
note = "Management app first"

[[project]]
name = "sparkhill"               # Blue Eel lives in sparkhill/blue_eel
usage = 8

[[project]]
name = "homer"
status = "low"                   # finish in-flight work, spikes only
until = 2026-12-31               # optional: reverts to "active" after this

[[project]]
name = "luggage"
status = "hold"
```

**The cap is the rule:** the `usage` of every product project plus
`[spikes] product` may not exceed `[split] product` (50%), and the same
for other work against `100 - product`. `chores priorities --check` fails
a file over either cap, and pane's sliders stop at it. Whatever a half
leaves unallocated (above: 50 - 20 - 12 - 8 - 5 = 5% of product usage)
is shared evenly by that half's `active` projects, so nothing has to be
listed to get some work.

Statuses, with one meaning each:

| Status | New feature work | Fixes | Spikes | Usage target |
| --- | --- | --- | --- | --- |
| `focus` (any project with `usage` set) | yes | yes | from its own % | the `usage` Jim set |
| `active` (anything not listed) | yes | yes | yes | an even share of its half's unallocated % |
| `low` | no new threads; in-flight PRs finish | priority fixes only | yes, from its half's spike % | 0 |
| `hold` | no | no | no | 0 |

Why one file in `genai` and not a field in each `docs/project.toml`:
products are "separate companies", but how Jim splits agent effort across
them is a portfolio decision, the way an investor splits money across
companies. It belongs to the domain that owns agent effort, the caps are
across projects, so one file can check them, and only 7 of 37 projects
have a `project.toml` yet. The file **replaces** the two hand-written
lists in `issues/README.md`, so the repo ends with no more central lists
than today. It changes rarely, so it won't collide the way the
append-only files did. (Open question 1.)

Optional knobs per project, only when needed: `max_threads` (default 2,
see below) and `until` (a date after which the entry falls back to
`active`, so "today's priority" expires on its own instead of going stale).

## 2. The product and other work split comes first

Every slot is filled in two steps: first **which half**, then **which
project** inside it. The halves are:

- **Product work:** issues in product-plane projects (`plane = "product"`,
  or decision 0019's `product` tier until every project has a
  `project.toml`), the same test `chores next-task` uses today.
- **Other work:** everything else: shared-plane and dev-plane projects
  and the root `issues/` folder (the gate, pane, genai, standards and so
  on).

`[split] product` is the target product share, 50% today. It is the one
number both the weekly pacer ([genai decision 0001](../decisions/0001-weekly-credit-pacing.md),
[PR 1209](https://github.com/jimhillr/monorepo/pull/1209)) and this
framework use. The pacer decides how many threads to start and passes
`--working` as today; next-task reads the split from the file instead of
its hard-coded 50%, so changing it is one edit Jim approves, never code.

The rules for the split:

1. **Each slot goes to the half that is further below its target.** The
   share is measured as today (the mean of threads working now and PRs
   merged in the last 7 days, by half), and each pick counts as soon as
   it is made, so a burst of eight picks alternates rather than all going
   one way.
2. **Spikes and interrupts count toward the half they are in.** A Bear
   Down spike is product work; a gate incident is other work. Neither can
   quietly push a half off target for long.
3. **Soft, never idle.** If the half that is behind has no workable issue,
   the slot goes to the other half rather than staying empty, and pane
   shows why ("product 38% vs 50%: no workable product issues"). A half
   that stays behind for lack of issues gets a planning spike in its
   biggest `focus` project (rule 5 in the next section).
4. **Jim can move the line.** A launch week might be 70/30, a gate rebuild
   week 30/70. Pane shows the actual split against the target whatever
   the number is.

## 3. How usage is split inside each half

Shares are of **usage**, estimated the way next-task already does for
the product split: the mean of (threads working now) and (PRs merged in
the last 7 days), per project. Imperfect on purpose; phase 5 swaps in
real per-thread usage once the session API exposes it.

1. **Interrupts come first.** An open incident
   ([operate decision 0001](../../../operate/docs/decisions/0001-incident-process.md)),
   red `main` on a project, a `kind: fix` with `priority: priority`, or a
   user-risk fix (the end-user risk domain) takes the next slot in any
   project that is not on `hold`. It counts toward its half and project.
   Capped at half of a burst so a flood of fixes can't stop all planned
   work; the cap never applies to an incident.
2. **Spikes: their own row in each half, 5% + 5% to start.** When a
   half's spikes are under their `[spikes]` %, the slot is a spike. A
   spike is a `kind: spike` issue (new kind, phase 2): time-boxed to one
   thread, and its deliverable is a plan, a decision, a prototype behind a
   flag, or new issue files, never a production feature. It picks from
   `low` and `active` projects, oldest spike first, never `hold`. This is
   where "design work on lower priority" happens without stealing focus.
3. **Everything else goes to the project furthest below its usage %.**
   Each slot goes to the project in the chosen half with the largest gap
   between its target and its actual share that has a workable issue and
   is under its thread cap. Inside the project the usual order still
   decides (priority, epic, phase, order).
4. **Per-project thread cap, default 2.** This is what keeps the work
   multi-project: a 20% project gets the most threads over the week, but
   never so many at once that they edit the same files (the gate refuses
   a landing when a branch and main changed the same lines). Jim can
   raise a cap for a project with well-split work.
5. **Starved focus projects make planning spikes.** If a `focus` project
   is under its % because it has no workable issues, the slot becomes a
   spike on that project whose job is to write its next issues from its
   roadmap. A focus project should never sit idle for lack of issue files.

Worked example with the file above: product is 50%, of which Bear Down
20%, Cookbook 12%, Sparkhill 8%, product spikes 5%, and the last 5% shared
by cahokia, my_lang and psy_ents (about 1.7% each). Over a week Bear Down
gets two and a half times Sparkhill's usage, every active product still
gets the odd thread, homer and controlled_chaos get only spikes and fixes,
and luggage gets nothing. The other-work half has 5% for spikes and 45%
shared evenly by its active projects until Jim sets percentages there
(open question 3).

## 4. Outstanding work and weeks to finish

For each project, `chores priorities` estimates how much work is left and
how long it takes at the project's usage %:

- **Outstanding work** is its workable issue files (`todo` and `fix`, not
  human tasks), each counted as one thread, or by an optional `size`
  front matter field (`s` = half a thread, `m` = one, `l` = three; added
  in phase 2, default `m`). Issues held with `agent-ignore` and open PRs
  are shown beside it, not in it.
- **Threads a week** is how many threads a full week of usage buys,
  measured from history: threads started in the last 7 days divided by
  the seven-day utilization the pacer reads (for example 45 threads at
  75% used is 60 threads for a full week). Until a week of data exists it
  uses 60.
- **Weeks to finish** = outstanding threads / (threads a week x the
  project's usage %). Bear Down with 30 issues at 20% of 60 threads a
  week: 30 / 12 = 2.5 weeks. A project at 0% shows "not scheduled".

It is a floor, not a promise: it only counts work already written as
issue files (pane says so and shows the project's roadmap items not yet
turned into issues), it assumes every thread lands, and threads differ in
size. Phase 5 replaces the thread count with measured usage per thread.

## 5. How `chores next-task` picks

Phase 2 changes [chores/src/next_task.rs](../../../chores/src/next_task.rs)
and [chores/src/planes.rs](../../../chores/src/planes.rs) (split into a new
`priorities` module, so no file grows):

- Read `genai/priorities.toml`; fall back to the `issues/README.md` lists
  until phase 1 retires them, so nothing breaks mid-migration.
- Keep the flags: `--working`, `--exclude`, `--skip`, `--count`, `--days`,
  `--project`, `--no-balance` (plain order). Add `--explain`.
- Each pick's `reason` says why in one line, which the coordinator pastes
  into the thread: "product 44% vs 50%; bear_down 14% vs 20%, 1 of 2
  threads", or "other-work spikes 2% of 5%: forge spike".
- A `chores priorities` command prints the table pane shows (below),
  with `--json` for pane and `--check` for the audit, so agents and Jim's
  chat get the same view.

The weekly pacer, the credit window check, `start-a-new-task` and the
coordinator don't change how they call next-task; they get better picks.

## 6. How Jim sets and changes priorities

- **In chat (works from phase 1):** Jim says "Bear Down to 25% this
  week". The coordinator opens a one-file PR editing
  `genai/priorities.toml`, quoting Jim's message, and asks him to approve
  it with its link. The file is a protected path: only a human approval
  lands it, so no agent can reprioritize itself (open question 5).
- **In pane (phase 4):** on the Priorities page each project row has a
  usage slider. The two halves have their own totals and each stops at
  its cap (50% product, 50% other, or whatever `[split]` says), and every
  row's weeks to finish recomputes as Jim drags, so he sees the trade
  before saving: "Bear Down 25%: 2.0 weeks; Cookbook 7%: 6.4 weeks". He
  can also set status and `until`, then taps Save. Pane writes the file
  through its `pane-edit` PR on Jim's own account
  ([api-edits route](../../../pane/issues/api-edits-route-pane-worker-inserts.md)),
  so his tap is both the request and the approval.
- **Expiry instead of upkeep:** `until` reverts a temporary priority, and
  `review_by` makes pane and the weekly human digest ask Jim to confirm or
  change the file once it is two weeks old.

## 7. What pane shows

A **Priorities** page, and one line on Today:

- **Split gauge, at the top of the page and on Today:** "Product 46% /
  other 54% this week (target 50/50)", one bar with the target marked,
  for now and for the last 7 days: green within 5 points of the target,
  amber beyond, with the reason when a half is starved of issues.
- **Today line:** "Effort follows priorities: 2 of 3 focus projects on
  target" (green), or which focus project is starved and why ("bear_down
  4% vs 20%: no workable issues, planning spike started").
- **Two tables, product and other work, one row per project:** status,
  usage % set (a slider in phase 4) and actual (now and last 7 days),
  outstanding work (issues and threads), weeks to finish at the set %,
  threads working now against the cap, open PRs, the next issue next-task
  would pick, and `until`. Each table ends with its spikes row, its
  unallocated row and its total against the cap.
- **Breakdown strip:** inside each half, planned work vs spikes vs
  interrupts this week.
- **Spike list:** spikes run this week and what each produced (plan,
  decision, issues).
- **Staleness:** when `review_by` passed, a "Confirm or change
  priorities" action at the top of the action list.

Pane's snapshot gets this from `chores priorities --json` at build time,
plus the working threads it already reads, so pane adds no service and
no vendor.

## Phases

Each phase is one issue file and one PR (follow-ups in
[genai/issues/](../../issues/) and [pane/issues/](../../../pane/issues/)):

0. **Backlog page (built 2026-12-06).** Jim, 2026-12-06: "I am having
   a hard time knowing how much outstanding work there is." Pane's Backlog
   page counts open issue files per project, product work first, with the
   weeks-of-usage floor from section 4 at 60 threads a week, before any
   usage percentages exist. Phase 3 grows it into the Priorities page.
   Jim then added (2026-12-06) that agents must register and assign
   themselves to projects so parallel agents don't collide: phase 2b, built as claim files on a `claims` data branch
   ([genai decision 0003](../decisions/0003-claims-in-the-repo.md)),
   with [skills adopting it](../../issues/agents-claim-projects-in-skills.md).
1. **Priorities file.** `genai/priorities.toml` seeded from Jim's current
   priorities, `genai/docs/priorities.md` (format, statuses, caps, who
   changes it), `chores priorities` (table with outstanding work and
   weeks to finish, `--json`, `--check` for the caps in the audit), the
   file as a protected path, glossary entries (focus, spike, usage
   target), and next-task reading it in place of the `issues/README.md`
   lists, which this phase deletes.
2. **Picking by usage %.** The split, interrupts, spike rows, gap-based
   picking, thread cap and planning spikes in next-task; `kind: spike`
   and the optional `size` field in the issue format and audit; update
   [genai/AGENTS.md](../../AGENTS.md),
   [orchestration.md](../orchestration.md), the
   [start-a-new-task skill](../../../.agents/skills/start-a-new-task/SKILL.md)
   and [issue-management.md](../../../standards/docs/issue-management.md).
3. **Pane Priorities page, read-only**, with the split gauge, the two
   tables and weeks to finish, and the Today line.
4. **Edit priorities from pane**, with capped sliders and live weeks to
   finish, after pane's `/api/edits` route lands.
5. **Better usage signals** (backlog): measure shares and weeks to finish
   by per-thread usage when the session API exposes it, instead of counts.

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (37 projects) | $0: a TOML file, a local `chores` command, a pane page | None new; pane builds its snapshot as today | About 5 threads once (one per phase); each pick costs nothing extra |
| 5x (about 185 projects) | $0 | None | Same build; the file stays short because unlisted projects share their half's unallocated % |
| 100x (about 3,700 projects) | $0 | Pane's snapshot size: show the top 50 and the starved ones, not every row | Per-project percentages stop being something Jim can maintain; percentages move to groups (planes, portfolios like `small_products`), a phase-6 issue at that point |

## Downsides

- **Counts are a rough proxy for usage.** A thread on a hard bug and a
  one-line docs PR count the same, and weeks to finish is only as good as
  the issue files. Accepted for now; `size` and phase 5 improve it. It
  must not tempt agents to split PRs to look busy, which the
  [reviewer rules](../../../standards/docs/pull-requests.md) already
  forbid.
- **Percentages invite false precision.** Shown as targets with an actual
  beside them, never promises; the gauge is green within 5 points.
- **Active projects get little.** At under 2% each they move slowly. That
  is the point of ranking, and spikes and fixes keep them from rotting.
- **A stale file misleads agents.** `until` and `review_by` limit that.
- **One more protected path for Jim to approve.** One tap from pane, and
  changes are rare.

## Open questions for Jim

Approving the PR accepts the recommendation on each.

1. **Where priorities live.** One `genai/priorities.toml` (recommended:
   one place to set percentages and check the caps, replaces the README
   lists) or a `[priority]` table in each project's `docs/project.toml`
   (more independent, but the caps span files and 30 projects lack one).
2. **Spike size.** 5% of usage in each half (recommended), or a fixed one
   spike thread a day.
3. **Other-work half.** Share its 45% evenly among active projects until
   you set percentages there (recommended), or set them now.
4. **The 50/50 split.** Keep it as `[split] product = 50`, shared with
   the weekly pacer, that you can change in the file (recommended), or
   keep it fixed in code.
5. **Who approves a priority change.** Only a human approval
   (recommended: agents can't reprioritize themselves), or the reviewer
   account may approve a PR that quotes your chat message.
