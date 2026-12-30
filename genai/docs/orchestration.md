# Multi-vendor agent orchestration

This document defines the **Common Thread Creation Protocol** shared by every AI coding agent vendor working in `jimhillr/monorepo`, followed by the **Vendor Adapter Matrix** mapping each step to Claude and Gemini/Antigravity. The normative rules live in [genai/AGENTS.md](../AGENTS.md), per-vendor capability & model profiles live in [genai/agents/](../agents/README.md), and the `genai` CLI (`genai agents`, `genai pace`, `genai bootstrap`) automates startup checks and pacing.

## Common Thread Creation Protocol

Every orchestrator — regardless of vendor — runs the same six-step cycle whenever it decides whether to start new worker threads, invoked in one step through the [start-orchestrator](../../.agents/skills/start-orchestrator/SKILL.md) skill (`genai bootstrap --fetch`).

Each orchestration cycle gates on usage first, inventories active work, computes a safe thread count, picks balanced issues with `chores next-task` paired with per-task model recommendations, spawns isolated workers via its vendor adapter, and tears them down once their PRs are ready.

```mermaid
flowchart TD
  accTitle: Common multi-vendor thread creation protocol
  accDescr: Six-step loop from pre-flight usage gate and active inventory through thread count calculation, chores next-task selection, vendor-adapter spawn, and clean teardown.
  gate["1. Pre-flight usage gate"] -- "overage or 429" --> stop["Stop: start 0, alert Jim"]
  gate -- "ok" --> inv["2. Active inventory (genai bootstrap)"]
  inv --> count["3. Count & split (pr_workers + actor_workers)"]
  count -- "n = 0 (hold or at cap)" --> wait["Wait: start 0 threads"]
  count -- "n > 0" --> pick["4. chores next-task + model selection"]
  pick --> spawn["5. Vendor-adapter spawn"]
  spawn --> close["6. Handoff & clean teardown"]
```

### Step 1: Pre-flight usage gate

Before counting or picking tasks, check vendor usage and forge health (`genai bootstrap --fetch` checks auth and forge budgets automatically):

1. **Hard stop check:** if any vendor session reports overage (`isUsingOverage`, paid/extra usage) or a quota/rate-limit error (`rejected`, HTTP 429, or vendor quota notice), **STOP**. Start `0` new threads, let running workers finish their current step without exceeding budgets, never enable paid overages ([cost/AGENTS.md](../../cost/AGENTS.md)), and report the stop to Jim.
2. **Forge write budget check:** verify `chores forge budget` (and check for any active forge stop file from `chores creds stop <host>`). If a forge is rate-limited, follow [operate/docs/runbooks/incident-response.md](../../operate/docs/runbooks/incident-response.md) and start `0` new threads.
3. **Select telemetry mode from `genai/agents/<id>.toml`:**
   - **`metered`:** rolling-window utilization and reset times are programmatically readable (Claude today).
   - **`manual_or_conservative`:** rate-limit telemetry is not programmatically readable (Gemini/Antigravity today); use conservative mode unless `(u7, d)` are passed manually.

### Step 2: Active inventory

`genai bootstrap` collects the current working state so parallel threads never collide on the same project, epic, hot file, or issue:

1. Count `W`: currently **working** threads/subagents (exclude the orchestrator itself, scheduled check runs, and threads idle waiting on Jim).
2. Count `active_forge_writers`: open `jimhillr-agt` draft GitHub PRs updated within the last 2 hours (capped at `forge_writer_cap = 5` in [standards/reviewers.toml](../../standards/reviewers.toml)).
3. List `conflicting_projects` & `hot_files_in_flight`: projects and shared files (`AGENTS.md`, `chores/src/main.rs`) touched by active `jimhillr-agt` draft PRs.
4. List `open_pr_issues`: issue files (`issues/**/*.md`) already deleted or modified in open PRs so they are passed to `--skip`.

### Step 3: Count decision (`n`) and overflow split

Compute how many new threads `n` to start via `genai pace` or `genai bootstrap`:

- **With 6-day pacing telemetry (`u7`, `d`, optional `u5`)** ([genai decision 0001](decisions/0001-weekly-credit-pacing.md)):
  - **Five-hour hard stop (`HOLD_5H`):** if five-hour status is `rejected` or `u5 >= 0.90`, set `n = 0` (skip floor threads too) until its reset. Otherwise ignore the five-hour window.
  - **Pace line:** `L = min(1, (7 - d) / 6)`, gap `g = L - u7`.
  - **Ahead (`AHEAD`):** if `g < 0`, set `n = 0` (skip floor threads too).
  - **Behind (`BEHIND`):** `W* = ceil((1/144 + g/12) / t7)` (default `t7 = 0.0015`); `n = max(0, min(8, max(5, W*) - W))`.
  - **Split `n`:** `pr_workers = min(n, max(0, forge_writer_cap - active_forge_writers))`, and `actor_workers = min(actor_overflow_cap, n - pr_workers)` (`<= 4`) using [run-an-actor](../../.agents/skills/run-an-actor/SKILL.md) **only when `g > 0`**.
- **In Conservative mode** (no rolling-window telemetry):
  - Never burst blindly and start `0` actor overflow runs.
  - Enforce a strict ceiling of **at most 5 working threads** and **at most 5 active forge writers**: `pr_workers = max(0, 5 - max(active_forge_writers, W))`.
  - If Jim explicitly asks for a smaller batch (for example 1–3 targeted tasks), honor the lower bound.
- **Open thread cap:** there is **no cap** on idle/open threads waiting on Jim; only working threads `W` count toward the ceiling.

If `pr_workers == 0` and `actor_workers == 0`, stop the cycle without spawning anything.

### Step 4: Task selection via `chores next-task` and model routing

Always delegate selection to `chores next-task` (automatically invoked by `genai bootstrap` when `pr_workers > 0`):

```bash
cargo run --quiet --manifest-path chores/Cargo.toml -- next-task \
  --count <pr_workers> \
  --working <comma-separated active_projects> \
  --exclude <comma-separated conflicting_projects and epic:names> \
  --skip <issue paths already handled by open PRs>
```

`chores next-task` enforces:

- **Priority order:** `user-hazard` issues in any project -> root `priority: priority` issues -> focus projects (a `usage` percentage in [priorities.toml](../priorities.toml), highest first) -> remaining priority/backlog issues -> `polish` issues -> `TODO`/`FIX` comments.
- **Held and low projects:** skips projects with `status = "hold"` and takes only priority fixes and user hazards from `status = "low"` ones in [priorities.toml](../priorities.toml) ([format](priorities.md)).
- **Product share `>= 50%`:** prefers product-plane issues whenever working threads plus the last 7 days of `main` merges put products below half ([decision 0013](../../standards/docs/decisions/0013-credit-window-scheduler.md#product-share-2026-11-28)).
- **Conflict avoidance:** picks at most one issue per project/epic so parallel PRs stay independent.
- **Batches:** each pick names the project's next to-dos (`batch`, `--batch <n>`, 3 in all by default) for the same thread and PR. Give the worker all of them, and pass all of them to `--skip` while it works. A user hazard goes alone.
- **Live claims:** with `--claims`, also leaves out issues and projects held on the `claims` data branch ([genai decision 0003](decisions/0003-claims-in-the-repo.md)); a worker claims its pick with `chores claims claim <project> --item <issue>`. Skills adopt it in [this issue](../issues/agents-claim-projects-in-skills.md).

`genai bootstrap` pairs each candidate task with an explicit worker model from `genai/agents/<id>.toml`:

- **`worker_complex_model`** (`pro` / `opus`) for Rust, Wasm, Cloudflare Worker, `infra`, `secrets`, `auth_sdk`, `threat`, `risk`, `chores`, `evals`, or architecture work.
- **`worker_simple_model`** (`flash` / `sonnet`) for localized docs, user guides, metadata, or copy updates.

### Step 5: Vendor-adapter spawn

For each selected issue, invoke the vendor adapter to:

1. Provision an isolated workspace (session clone or dedicated `git worktree` branched from fresh `origin/main`).
2. Supply the worker with the explicit model, the repo rules ([AGENTS.md](../../AGENTS.md), [start-a-new-task](../../.agents/skills/start-a-new-task/SKILL.md), [open-pull-request](../../.agents/skills/open-pull-request/SKILL.md)), the assigned issue path, its isolated workspace path, and its branch name.
3. Enforce the shared delivery contract:
   - Author/committer is `jimhillr-agt <agt@jimhillr.com>` via `chores creds` (never Jim's personal account).
   - Delete the issue file in the same PR and update affected docs/evals.
   - Run project CI locally (`chores quality --check` for Rust) plus `bash standards/scripts/audit.sh`.
   - Build the PR description with `chores pr-body --base origin/main`.
   - Push to both forges (`chores creds push`) and open a **draft** PR on **GitHub only** (`chores creds pr`).
   - Watch GitHub Actions PR CI until every check on the head commit is green (move back to draft before pushing any fix).
   - Mark the PR ready for review (`chores creds change update <branch> --ready`). Never self-approve or enable auto-merge.
   - Use clickable Markdown links for every PR, commit, file, issue, doc, and URL.

### Step 6: Lifecycle, handoff & clean teardown

1. **Never idle without saying why:** before pausing on CI, human review, or a question, the worker posts what it is waiting on and when it expects to continue.
2. **Handoff:** when the worker reports a green, ready-for-review PR (or a human blocker), the orchestrator summarizes the result to Jim with clickable Markdown links.
3. **Teardown:** once a worker's PR is ready/merged (or cancelled), the orchestrator closes or kills the worker thread/subagent and removes any temporary local `git worktree` so the host stays clean and `W` immediately reflects available capacity.

---

## Vendor Adapter Matrix

Each agent vendor implements the same protocol through its profile in `genai/agents/<id>.toml` and its own native primitives:

| Capability | Anthropic Claude | Google Gemini / Antigravity |
| --- | --- | --- |
| **Capability profile** | [genai/agents/claude.toml](../agents/claude.toml) | [genai/agents/antigravity.toml](../agents/antigravity.toml) |
| **Adapter doc & startup skill** | [claude-orchestration.md](claude-orchestration.md) + [start-orchestrator](../../.agents/skills/start-orchestrator/SKILL.md) | [antigravity-orchestration.md](antigravity-orchestration.md) + [start-orchestrator](../../.agents/skills/start-orchestrator/SKILL.md) |
| **Start orchestration** | Dedicated Claude project ("Monorepo") coordinator + hourly "Weekly credit pacer" scheduled task ([claude-setup.md](../../standards/docs/runbooks/claude-setup.md), [weekly-credit-pacer.md](../../standards/docs/scheduled-tasks/weekly-credit-pacer.md)) | Any Antigravity conversation running `/start-orchestrator` or `genai bootstrap --fetch` |
| **Read usage & rate limits** | Programmatic via `list_events` (`kinds: ["rate_limit_event"]`) reading `unifiedWindows.five_hour`, `seven_day`, `isUsingOverage`, `status` | Not programmatically readable today; use manual `(u7, d)` inputs or conservative mode and stop immediately on any 429/quota notice |
| **Thread ceiling & pacing** | **Metered 6-day pacing:** `L = min(1, (7 - d)/6)`, `HOLD_5H` on `u5 >= 0.90`/`rejected`, `STOP` on overage/`rejected`, `n <= 8`, up to 5 PR writers + up to 4 actor overflow runs when `g > 0` | **Conservative ceiling:** `<= 5` working threads and `max(0, 5 - active_forge_writers)` PR slots with no blind bursts (or 6-day pacing when `(u7, d)` are passed) |
| **Model routing** | `opus` (`worker_complex_model`) vs `sonnet` (`worker_simple_model`) per session | Explicit `Model: "pro"` vs `Model: "flash"` on every `invoke_subagent` (avoid Plan-Execute `inherit` degradation) |
| **Workspace isolation** | Ephemeral per-thread `session_clone` | Subagents share VM filesystem; isolate every worker in `~/worktrees/<slug>` (`git_worktree`) |
| **Spawn workers** | Coordinator starts project threads with `start-a-new-task` or `run-an-actor` | Orchestrator defines `monorepo-worker` (`define_subagent`) and spawns via `invoke_subagent` with worktree path & branch |
| **Monitoring & handoff** | `list_threads` and `message_coordinator`; threads message Jim or resolve | Reactive wakeups via `send_message` from workers back to the orchestrator conversation |
| **Close / teardown** | Worker resolves its own thread (`set_thread_resolved`); sandbox is ephemeral | Orchestrator terminates finished workers (`manage_subagents` `kill`) and removes worktrees (`git worktree remove --force ~/worktrees/<slug>`) |
| **Credentials & identity** | Claude GitHub App + `chores creds` acting as `jimhillr-agt` | `chores creds setup` + `chores creds login --label antigravity` (secrets session), git identity `jimhillr-agt <agt@jimhillr.com>` |

### Adding a future vendor adapter

When adding a new AI coding agent vendor:

1. Confirm vendor approval and budget with Jim first ([cost/AGENTS.md](../../cost/AGENTS.md)).
2. Add a capability & model profile in `genai/agents/<vendor>.toml` following [genai/agents/README.md](../agents/README.md) and validate with `genai agents --check`.
3. Create an adapter doc in `genai/docs/<vendor>-orchestration.md` and wire it into [start-orchestrator](../../.agents/skills/start-orchestrator/SKILL.md).
4. Add a column to the **Vendor Adapter Matrix** above.
5. Default the adapter to `telemetry_mode = "manual_or_conservative"` (`<= 5` working threads, no blind bursts) until programmatic rate-limit telemetry is verified and documented.
