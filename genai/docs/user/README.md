# genai user guide

## Who it's for

Jim, human collaborators, and AI coding agents (Claude, Gemini/Antigravity, and future vendors) coordinating parallel work across `jimhillr/monorepo`. It gives operators one consistent way to launch orchestration sessions and gives agents one shared set of concurrency, usage-ceiling, and handoff rules.

## Getting started

There is nothing to install for `genai` itself beyond the standard repo tooling (`mise` and `cargo` for `chores`). Before starting an orchestration session:

1. Read the multi-vendor rules in [genai/AGENTS.md](../../AGENTS.md) and the root [AGENTS.md](../../../AGENTS.md).
2. Confirm your agent session credentials are active (`chores creds setup` and, when no agent key is present, `chores creds login --label <vendor>`; see [chores/README.md](../../../chores/README.md)).
3. Pick the vendor adapter for your tool:
   - **Gemini/Antigravity:** follow the [start-antigravity-orchestrator](../../../.agents/skills/start-antigravity-orchestrator/SKILL.md) skill and [docs/antigravity-orchestration.md](../antigravity-orchestration.md).
   - **Claude Code:** follow [standards/docs/runbooks/claude-setup.md](../../../standards/docs/runbooks/claude-setup.md) and [standards/docs/scheduled-tasks/weekly-credit-pacer.md](../../../standards/docs/scheduled-tasks/weekly-credit-pacer.md).

## How to start an Antigravity orchestration thread

1. Open a Gemini/Antigravity conversation inside the repository checkout on clean `origin/main` with an active `chores creds` session.
2. Invoke the [start-antigravity-orchestrator](../../../.agents/skills/start-antigravity-orchestrator/SKILL.md) skill (or ask the agent to follow it).
3. The orchestrator defines the reusable `monorepo-worker` subagent, checks active workers and open PRs, and stays within the conservative ceiling of at most 5 working threads.
4. For each task selected by `chores next-task`, the orchestrator creates a dedicated `git worktree` under `~/worktrees/<slug>` on branch `antigravity/<slug>` and spawns a worker isolated to that worktree.
5. Once a worker reports a green, ready-for-review GitHub PR, the orchestrator closes the subagent and removes its temporary worktree.

## How to check concurrency and usage ceilings

- Follow the **Common Thread Creation Protocol** in [docs/orchestration.md](../orchestration.md): pre-flight usage gate, active inventory, count decision `n`, `chores next-task` selection, vendor-adapter spawn, and clean teardown.
- On vendors with readable rolling-window telemetry (Claude today), use the weekly pacing rule from [genai decision 0001](../decisions/0001-weekly-credit-pacing.md) (start threads only while the seven-day window is behind a straight line to 100% at day 6, at most 8 a run, 5-thread floor while behind; the five-hour window is only a hard stop).
- On vendors without programmatic rate-limit telemetry (Gemini/Antigravity today), never exceed **5 working threads** and never burst blindly.
- On any overage flag, quota error, or HTTP 429 rate-limit response on any vendor or forge, immediately start 0 new threads and report the stop to Jim.

## Getting help

- If a worker hits a forge rate limit, credential expiry, or broken CI on `main`, see [operate/docs/runbooks/incident-response.md](../../../operate/docs/runbooks/incident-response.md) and [chores/README.md](../../../chores/README.md).
- To propose a rule change or add a new vendor adapter, open an issue file in `genai/issues/` using the [write-issue](../../../.agents/skills/write-issue/SKILL.md) skill or ask Jim in the project chat.
