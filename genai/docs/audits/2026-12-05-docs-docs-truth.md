# genai: docs against the code

- Actor: docs
- Audit: docs-truth
- Target: genai
- Date: 2026-12-05
- Commit: `c1c737f` (`main`)

Charter: make every README, AGENTS.md, standard and user guide true to
the code and useful to its reader. Rules read:
[documentation.md](../../../standards/docs/documentation.md) and the
[glossary](../../../standards/docs/glossary.md).

## Since last look

First look. No actor has audited genai, a domain added on 2026-12-02.
The coordinator's product targets had all been audited in the last day,
so this run took a dev-plane target the docs actor had never looked at.

## Scope

Every file in `genai/` (README, AGENTS.md, CONTRIBUTING.md, mission,
orchestration, Antigravity adapter, user guide, `project.toml`,
`mise.toml`), checked against:

- `chores` built from `main`: `next-task`, `creds` (and `creds login
  --label`), `forge mr update --ready`, `forge budget --repo`,
  `pr-body --base` all exist with the flags genai names; `tiers.rs` and
  `next_task.rs` for the product share and priority order.
- `[budgets]` in `standards/reviewers.toml` (5 threads, 20 and 30 PRs a
  day, 150 writes an hour: all match).
- [Decision 0013](../../../standards/docs/decisions/0013-credit-window-scheduler.md),
  [decision 0036](../../../standards/docs/decisions/0036-audits-for-spare-credits.md)
  and the [credit window prompt](../../../standards/docs/scheduled-tasks/credit-window.md):
  the formulas (`p`, `t`, `e`, burst, hold, floor, 0.04 default) match.
- [Forge decision 0005](../../../forge/docs/decisions/0005-machine-identities.md),
  the root [AGENTS.md](../../../AGENTS.md), the
  [start-antigravity-orchestrator](../../../.agents/skills/start-antigravity-orchestrator/SKILL.md)
  skill and the Claude and Gemini setup runbooks.
- Every relative link in genai (all resolve).

## Findings

1. **The shared protocol has no actor runs.** Decisions 0013 and 0036
   make `run-an-actor` the overflow for burst slots PR work can't take,
   with a both-windows headroom rule and a cap of 4 a check, and the
   credit window prompt applies it. genai, which the root AGENTS.md names
   as the home of the multi-vendor rules, never mentions actors: not in
   the count step, the spawn step or the vendor matrix.
   [orchestration-actor-runs](../../issues/orchestration-actor-runs.md)
2. **"Via `chores creds`" sets no git identity, and the rule disagrees
   with the root (fix).** genai says commits use `jimhillr-agt
   <agt@jimhillr.com>` "via `chores creds`"; `creds setup` only installs
   the credential helper and remotes, and the Antigravity runbook sets
   the identity by hand. The root AGENTS.md allows `Claude
   <noreply@anthropic.com>` for local commits, while forge decision 0005
   says every agent commit is `jimhillr-agt`.
   [agent-identity-source](../../issues/agent-identity-source.md)

## Smaller notes

- AGENTS.md says the product share reads "`docs/project.toml` `tier =
  "product"` / `plane = "product"`". `tiers.rs` reads only `tier`, no
  product project has a `docs/project.toml` yet (only seven dev-plane
  projects do), so the side comes from the `FALLBACK_PRODUCTS` copy of
  decision 0019, and the `[planes.product]` list in `reviewers.toml` is
  not read. Fix the wording with the phase 1 work below.
- Every rule in genai is prose that only prompts apply: nothing checks
  the 5-thread Conservative ceiling or the one-issue-per-thread rule. That
  fits a phase-0 tooling domain, but the user guide could say so.
- The ordering of the count rules reads differently in two places:
  decision 0013 lists burst (5) before ease off (6) and says ease off
  "holds even" then; orchestration.md checks hold first. Same result,
  and genai's order is the clearer one.
- genai has no `issues/` folder until this audit's patch; the user guide
  already sends rule changes there.

## Already tracked

- The docs `ci` task checks nothing, so genai's CI is green whatever its
  docs say: [docs-only-ci-checks-nothing](../../../deploy/issues/docs-only-ci-checks-nothing.md).
- `docs/project.toml` for every project, which would make the product
  share read what genai says:
  [product-strategy-phase-1-project-metadata](../../../standards/issues/product-strategy-phase-1-project-metadata.md).

## Not checked

- The Antigravity tools genai names (`define_subagent`,
  `invoke_subagent`, `manage_subagents`, `/teamwork`): no Antigravity
  session was available, so the adapter was read only for consistency
  with the shared rules and the skill (they agree).
- `chores creds login` against the live broker.
