# 0003. Agents claim projects with files on a `claims` data branch

- Status: Proposed (Jim's direction in the project thread, 2026-12-07; accepted when he approves its PR)
- Decided by: Jim
- Date: 2026-12-07
- Plan: [2026-12 work prioritization](../plans/2026-12-work-prioritization.md), phase 2b
- Builds on: [genai decision 0002](0002-work-prioritization.md) (the per-project thread cap),
  [decision 0004](../../../standards/docs/decisions/0004-database-engine.md) (files before databases, amended here)

## Context

Jim, 2026-12-06: "I think the prioritization feature also needs an
assignment feature so that if multiple agents are working they don't
conflict with each other. Agents can register their existence and then
assign or unassign themselves from a project." The only guard today is
the coordinator passing `--working` and `--skip` to `chores next-task`,
which lives in one session's head.

Designing it on 2026-12-07, Jim steered three times:

1. "make this a generic api that anyone that wants to stake claim to a
   project can use. Agents would just be one consumer."
2. "Why would the broker be involved in this at all other than issuing
   tokens?" So the secrets broker only issues tokens (now a rule in
   [secrets/AGENTS.md](../../../secrets/AGENTS.md)).
3. "Pane can likely just have everything stored in the repo. I think that
   would be useful as then the context is there for agents. Lets try very
   hard not to have a database for any features." That replaced a claims
   API on a shared D1 database (the first version of PR 1263).

## Options

| Option | Speed | Races | Verdict |
| --- | --- | --- | --- |
| Claim files committed to `main` | Minutes to hours: each claim is a PR through the gate, with an approval | Resolved by the gate | Too slow for a claim an agent makes as it starts |
| **One file per holder on a `claims` data branch (chosen)** | **Seconds: one non-forced push** | **A push is all-or-nothing on the branch tip; the loser re-reads, re-checks and retries** | **Repo files, no database, readable by any agent with git** |
| A branch or ref per claim (`claims/<project>/<holder>`) | Seconds | Ref creation is atomic | Not files; caps across a project need listing every ref |
| A database (D1, a Durable Object) | Milliseconds | Atomic SQL | Ruled out by Jim (no database for features) |

## Decision

1. **Claims are files on the `claims` branch.** One TOML file per holder,
   `claims/<holder>.toml`: kind (`agent`, `person`, `tool`), label, link,
   project, optional item (an issue file), and claimed and expiry times.
   The branch is never merged, like `evals-results`, and never deleted
   by the branch cleanup.
2. **`chores claims` reads and writes it** (`claim`, `renew`, `release`,
   `list`). A write builds its commit with git plumbing and a throwaway
   index, so the session's checkout is never touched, and pushes without
   force; a refused push means someone else wrote first, so it fetches,
   re-checks and retries (5 tries). The push skips the repo's git hooks,
   which run project CI for code, since a claims commit holds none.
3. **The rules:** an item has one holder; a project has at most 2 unless
   the claim names its own cap (genai decision 0002); a claim expires after
   2 hours unless renewed; expired files are ignored and removed by the
   next write.
4. **`chores next-task --claims`** folds live claims into `--working`,
   `--skip` and `--exclude`. Skills adopt it in a
   [follow-up](../../issues/agents-claim-projects-in-skills.md), and pane
   shows it on the Backlog page in
   [another](../../../pane/issues/backlog-show-assigned-agents.md).
5. **It lives on GitHub**, the default forge, like `evals-results`, and is
   pushed through `chores creds` credentials. When GitHub is down, agents
   pick work without claims.

## Consequences

- Any agent of any vendor, and any person with git, sees who holds what
  with `chores claims list` or `git show github/claims:claims/`.
- No database, service, secret or deploy is added.
- Claims are advisory: an agent that skips `chores claims` can still pick
  a claimed project.

## Cost at scale

| Scale | Money | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (37 projects, ~5 agents) | $0 | Forge writes: a push per claim, release and hourly renew, ~15 an hour of the 150 an hour per account budget | A few seconds of git per claim |
| 5x projects (~25 agents) | $0 | ~75 pushes an hour, half the budget: renew every 2 hours with a 4-hour lease | Same |
| 100x projects (~500 agents) | $0 | Pushes far past the budget and push races grow: claims move to one file per project per hour, or a ref per claim, or a decision for something else | Same per agent |

## Downsides

- Writes cost forge API budget, and one push in a race is wasted.
- A crashed session's claim lasts up to 2 hours, so its project looks busy
  that long (`release` from another session frees it by hand).
- It depends on GitHub as a store, which "GitHub is only a forge" frowns
  on; the branch is plain git, so it moves to the other forge by changing
  `JIMHILLR_CLAIMS_REMOTE`.
