# Multi-vendor agent orchestration

This document defines the **Common Thread Creation Protocol** shared by every AI coding agent vendor working in `jimhillr/monorepo`, followed by the **Vendor Adapter Matrix** mapping each step to Claude and Gemini/Antigravity. The normative rules live in [genai/AGENTS.md](../AGENTS.md).

## Common Thread Creation Protocol

Every orchestrator — regardless of vendor — runs the same six-step cycle whenever it decides whether to start new worker threads.

Each orchestration cycle gates on usage first, inventories active work, computes a safe thread count, picks balanced issues with `chores next-task`, spawns isolated workers via its vendor adapter, and tears them down once their PRs are ready.

```mermaid
flowchart TD
  accTitle: Common multi-vendor thread creation protocol
  accDescr: Six-step loop from pre-flight usage gate and active inventory through thread count calculation, chores next-task selection, vendor-adapter spawn, and clean teardown.
  gate["1. Pre-flight usage gate"] -- "overage or 429" --> stop["Stop: start 0, alert Jim"]
  gate -- "ok" --> inv["2. Active inventory"]
  inv --> count["3. Count decision (n)"]
  count -- "n = 0 (hold or at cap)" --> wait["Wait: start 0 threads"]
  count -- "n > 0" --> pick["4. chores next-task (--count n)"]
  pick --> spawn["5. Vendor-adapter spawn"]
  spawn --> close["6. Handoff & clean teardown"]
```

### Step 1: Pre-flight usage gate

Before counting or picking tasks, check vendor usage and forge health:

1. **Hard stop check:** if any vendor session reports overage (`isUsingOverage`, paid/extra usage) or a quota/rate-limit error (`rejected`, HTTP 429, or vendor quota notice), **STOP**. Start `0` new threads, let running workers finish their current step without exceeding budgets, never enable paid overages ([cost/AGENTS.md](../../cost/AGENTS.md)), and report the stop to Jim.
2. **Forge write budget check:** verify `chores forge budget` (and check for any active forge stop file from `chores creds stop <host>`). If a forge is rate-limited, follow [operate/docs/runbooks/incident-response.md](../../operate/docs/runbooks/incident-response.md) and start `0` new threads.
3. **Select telemetry mode:**
   - **Metered mode:** rolling-window utilization and reset times are programmatically readable (Claude today).
   - **Conservative mode:** rate-limit telemetry is not programmatically readable (Gemini/Antigravity today).

### Step 2: Active inventory

Collect the current working state so parallel threads never collide on the same project, epic, or issue:

1. Count `W`: currently **working** threads/subagents (exclude the orchestrator itself, scheduled check runs, and threads idle waiting on Jim).
2. List `active_projects`: one project name per working thread (use `repo` for root `issues/`).
3. List `active_epics`: any in-flight multi-phase epic that must stay sequential.
4. List `open_pr_issues`: issue files already being deleted by open agent PRs on GitHub/GitLab so they are passed to `--skip`.

### Step 3: Count decision (`n`)

Compute how many new threads `n` to start:

- **In Metered mode** ([genai decision 0001](decisions/0001-weekly-credit-pacing.md)):
  - Let `u7` and `u5` be seven-day and five-hour utilization (`0..1`), `d` days until the seven-day reset, and `W` the working threads.
  - **Five-hour hard stop:** if the five-hour status is `rejected` or `u5 >= 0.90`, set `n = 0` (skip floor threads too) until its reset. Otherwise ignore the five-hour window.
  - **Pace line:** `L = min(1, (7 - d) / 6)`, gap `g = L - u7`.
  - **Ahead:** if `g < 0`, set `n = 0` (skip floor threads too).
  - **Behind:** per-thread weekly cost `t7` = rise in `u7` per hour over 2 to 6 hours divided by `W` (default `0.0015`); `W* = ceil((1/144 + g/12) / t7)`; `n = max(0, min(8, max(5, W*) - W))`.
- **In Conservative mode** (no programmatic rate-limit telemetry):
  - Never burst blindly.
  - Enforce a strict ceiling of **at most 5 working threads**: `n = max(0, 5 - W)`.
  - If Jim explicitly asks for a smaller batch (for example 1–3 targeted tasks), honor the lower bound.
- **Open thread cap:** there is **no cap** on idle/open threads waiting on Jim; only working threads `W` count toward the ceiling.

If `n == 0`, stop the cycle without spawning anything.

### Step 4: Task selection via `chores next-task`

Always delegate selection to `chores next-task` rather than reading issue folders by hand:

```bash
cargo run --quiet --manifest-path chores/Cargo.toml -- next-task \
  --count <n> \
  --working <comma-separated active_projects> \
  --exclude <comma-separated active_projects and epic:names> \
  --skip <issue paths already handled by open PRs>
```

This enforces:

- **Priority order:** root `priority: priority` issues -> focus projects (a `usage` percentage in [priorities.toml](../priorities.toml), highest first) -> remaining priority/backlog issues -> `TODO`/`FIX` comments.
- **Held and low projects:** skips projects with `status = "hold"` and takes only priority fixes from `status = "low"` ones in [priorities.toml](../priorities.toml) ([format](priorities.md)).
- **Product share `>= 50%`:** prefers product-plane issues whenever working threads plus the last 7 days of `main` merges put products below half ([decision 0013](../../standards/docs/decisions/0013-credit-window-scheduler.md#product-share-2026-11-28)).
- **Conflict avoidance:** picks at most one issue per project/epic so parallel PRs stay independent.
- **Live claims:** with `--claims`, also leaves out issues and projects held on the `claims` data branch ([genai decision 0003](decisions/0003-claims-in-the-repo.md)); a worker claims its pick with `chores claims claim <project> --item <issue>`. Skills adopt it in [this issue](../issues/agents-claim-projects-in-skills.md).

### Step 5: Vendor-adapter spawn

For each selected issue, invoke the vendor adapter to:

1. Provision an isolated workspace (session clone or dedicated `git worktree` branched from fresh `origin/main`).
2. Supply the worker with the repo rules ([AGENTS.md](../../AGENTS.md), [start-a-new-task](../../.agents/skills/start-a-new-task/SKILL.md), [open-pull-request](../../.agents/skills/open-pull-request/SKILL.md)), the assigned issue path, its isolated workspace path, and its branch name.
3. Enforce the shared delivery contract:
   - Author/committer is `jimhillr-agt <agt@jimhillr.com>` via `chores creds` (never Jim's personal account).
   - Delete the issue file in the same PR and update affected docs/evals.
   - Run project CI locally plus `bash standards/scripts/audit.sh`.
   - Build the PR description with `chores pr-body --base origin/main`.
   - Push to both forges (`chores creds push`) and open a **draft** PR on **GitHub only** (`chores creds pr`).
   - Watch GitHub Actions PR CI until every check on the head commit is green (move back to draft before pushing any fix).
   - Mark the PR ready for review (`chores forge mr update <n> --repo github --ready`). Never self-approve.
   - Use clickable Markdown links for every PR, commit, file, issue, doc, and URL.

### Step 6: Lifecycle, handoff & clean teardown

1. **Never idle without saying why:** before pausing on CI, human review, or a question, the worker posts what it is waiting on and when it expects to continue.
2. **Handoff:** when the worker reports a green, ready-for-review PR (or a human blocker), the orchestrator summarizes the result to Jim with clickable Markdown links.
3. **Teardown:** once a worker's PR is ready/merged (or cancelled), the orchestrator closes or kills the worker thread/subagent and removes any temporary local `git worktree` so the host stays clean and `W` immediately reflects available capacity.

---

## Vendor Adapter Matrix

Each agent vendor implements the same protocol through its own native primitives:

| Capability | Anthropic Claude | Google Gemini / Antigravity |
| --- | --- | --- |
| **Start orchestration** | Dedicated Claude project ("Monorepo") coordinator session + hourly "Weekly credit pacer" scheduled task ([claude-setup.md](../../standards/docs/runbooks/claude-setup.md), [weekly-credit-pacer.md](../../standards/docs/scheduled-tasks/weekly-credit-pacer.md)) | Any Antigravity conversation converted via the [start-antigravity-orchestrator](../../.agents/skills/start-antigravity-orchestrator/SKILL.md) skill ([antigravity-orchestration.md](antigravity-orchestration.md)) |
| **Read usage & rate limits** | Programmatic via `list_events` (`kinds: ["rate_limit_event"]`) reading `unifiedWindows.five_hour`, `seven_day`, `isUsingOverage`, `status` | Not programmatically readable today; watch for inline quota/rate-limit/429 notices and stop immediately |
| **Thread ceiling & bursts** | **Metered mode:** floor 5 working threads; burst up to 8 new threads/run when `p < 0.85` (target 95%); hold if 100% > 1h early; weekly guard `u7 > e + 0.15` when `d > 0.5`; hard stop on `isUsingOverage` or `rejected` | **Conservative mode:** strict ceiling of `<= 5` working threads; no blind bursts; hard stop on any quota/rate-limit warning |
| **Workspace isolation** | Each Claude session gets its own sandboxed repo clone | Subagents inherit the shared VM filesystem (`Workspace: "inherit"`), so the orchestrator creates an isolated `git worktree` under `~/worktrees/<slug>` per worker |
| **Spawn workers** | Coordinator starts project threads with `start-a-new-task` | Orchestrator registers `monorepo-worker` with `define_subagent` (`enable_write_tools: true`) and spawns each worker via `invoke_subagent` with its worktree path and branch |
| **Monitoring & handoff** | `list_threads` and `message_coordinator`; threads message Jim or resolve | Reactive wakeups via `send_message` from workers back to the orchestrator conversation |
| **Close / teardown** | Worker resolves its own thread (`set_thread_resolved`); sandbox is ephemeral | Orchestrator terminates finished workers (`manage_subagents` `kill`) and removes worktrees (`git worktree remove --force ~/worktrees/<slug>`) |
| **Credentials & identity** | Claude GitHub App + `chores creds` acting as `jimhillr-agt` | `chores creds setup` + `chores creds login --label antigravity` (broker session), git identity `jimhillr-agt <agt@jimhillr.com>` |

### Adding a future vendor adapter

When adding a new AI coding agent vendor:

1. Confirm vendor approval and budget with Jim first ([cost/AGENTS.md](../../cost/AGENTS.md)).
2. Create a startup skill in `.agents/skills/start-<vendor>-orchestrator/SKILL.md` and an adapter doc in `genai/docs/<vendor>-orchestration.md`.
3. Add a column to the **Vendor Adapter Matrix** above.
4. Default the adapter to **Conservative mode (`<= 5` working threads, no blind bursts)** until programmatic rate-limit telemetry is verified and documented.
