---
name: start-orchestrator
description: Bootstrap an isolated multi-worker orchestrator session across any AI coding agent vendor (Gemini/Antigravity, Claude Code, or future vendors) using genai bootstrap, six-day credit pacing, per-agent capability profiles, and explicit per-task model selection. Use when starting or resuming an orchestrator session or running /start-orchestrator.
---

# Start orchestrator

One entry point to turn any AI coding agent session (Gemini/Antigravity, Claude Code, or future vendors) into a compliant orchestrator for `jimhillr/monorepo`.

Read [AGENTS.md](../../../AGENTS.md), [genai/AGENTS.md](../../../genai/AGENTS.md), [genai/docs/orchestration.md](../../../genai/docs/orchestration.md), and the vendor profile under [genai/agents/](../../../genai/agents/README.md) first.

## 1. Run `genai bootstrap --fetch`

Run the deterministic bootstrap CLI first from the repository root:

```bash
# If rolling-window telemetry is readable (Claude today), pass --u7, --days-to-reset, and --u5:
cargo run --quiet --manifest-path genai/Cargo.toml -p genai_cli -- \
  bootstrap --fetch --json

# Metered example:
# genai bootstrap --fetch --u7 0.20 --days-to-reset 5.0 --u5 0.30 --working 0 --json
```

`genai bootstrap` automatically:

1. Detects the active vendor (`antigravity` or `claude`) and loads its capability & model profile from `genai/agents/<id>.toml`.
2. Checks repository branch (`main`), cleanliness (`git status --porcelain`), and agent git identity (`jimhillr-agt <agt@jimhillr.com>`).
3. Checks `chores creds token github.com` without printing or logging any token.
4. Fetches `github --prune` + `origin main`, checks `chores forge budget --repo github`, queries open GitHub PRs via `curl -sS -K -` (Authorization header piped on stdin) to count `active_forge_writers` (open `jimhillr-agt` draft PRs updated in the last 2 hours), collects `open_pr_issues` and `conflicting_projects`/`hot_files_in_flight`, computes PR and actor worker counts, and picks candidate issues via `chores next-task --json` paired with per-task model recommendations.

If `identity_ok` is `false` or the primary checkout is dirty, fix those before spawning workers (for Antigravity, re-run `bash /home/antigravity/env-setup.sh`; see [standards/docs/runbooks/gemini-setup.md](../../../standards/docs/runbooks/gemini-setup.md)).

## 2. Authenticate automatically when `status = "needs_login"`

If `genai bootstrap` outputs `status = "needs_login"`:

- **On `broker_device_login` vendors (Antigravity):**
  1. Launch `chores creds login --label <agent_id>` in the background (so it keeps polling while waiting for approval).
  2. Read the printed `https://jimhillr-secrets.jim-hill-r.workers.dev/admin/approve?code=XXXX-XXXX` URL and 8-character code and immediately present a **one-tap clickable link / URL card** to Jim so he can approve with one tap (Cloudflare Access).
  3. Wait reactively for the background `chores creds login` command to exit `0` (`session active`).
  4. Re-run `genai bootstrap --fetch --json` now that credentials are active.
- **On `github_app_and_creds` vendors (Claude Code):** verify the Claude GitHub App connector is signed in as `jimhillr-agt` ([standards/docs/runbooks/claude-setup.md](../../../standards/docs/runbooks/claude-setup.md)), then re-run `genai bootstrap --fetch --json`.

## 3. Apply 6-day pacing, forge-writer cap, and actor overflow

Inspect `capacity` in the bootstrap output (or run `genai pace` directly when evaluating telemetry):

- **Hard stops win:** if `status` is `stopped`, `rate_limited`, or any session reports overage (`isUsingOverage`) or HTTP 429, start **0** new workers, never enable paid overages ([cost/AGENTS.md](../../../cost/AGENTS.md)), and alert Jim immediately.
- **`HOLD_5H` (`u5 >= 0.90` or five-hour `rejected`):** start **0** new workers until the five-hour reset.
- **`AHEAD` (`g < 0` on 6-day pace `L = min(1, (7 - d) / 6)`):** start **0** new workers (no floor threads).
- **`BEHIND` (`g >= 0` with telemetry) or conservative fallback (without telemetry):**
  - `pr_workers` is capped by remaining forge-writer slots: `max(0, forge_writer_cap - active_forge_writers)` (with `forge_writer_cap = 5` per `[budgets] threads = 5` in [standards/reviewers.toml](../../../standards/reviewers.toml)).
  - `actor_workers` (up to `4` per cycle, only when telemetry shows `g > 0`) runs read-only [run-an-actor](../run-an-actor/SKILL.md) audits when `n` exceeds available forge-writer slots.
  - Without readable telemetry (Antigravity conservative mode), keep `working <= 5` with **no blind bursts** (`pr_workers = max(0, 5 - max(active_forge_writers, working))`, `actor_workers = 0`).

## 4. Spawn isolated workers with explicit per-task models

Always honor the vendor profile in `genai/agents/<id>.toml` and the `conflicting_projects` / `open_pr_issues` / `hot_files_in_flight` returned by `genai bootstrap`:

### Google Gemini / Antigravity (`workspace_isolation = "git_worktree"`)

Follow [genai/docs/antigravity-orchestration.md](../../../genai/docs/antigravity-orchestration.md):

1. Define the `monorepo-worker` subagent once per session via `define_subagent` (`enable_write_tools: true`), enforcing strict worktree isolation, `jimhillr-agt <agt@jimhillr.com>` identity, local verification (`cargo fmt`, `cargo clippy -- -D warnings`, `cargo test`, `chores quality --check`, `bash standards/scripts/audit.sh`), `chores pr-body`, `chores creds push`, one-forge draft PR on GitHub via `chores creds pr`, green CI before `--ready`, and `send_message` reporting.
2. Create one dedicated `git worktree` per selected task from clean `origin/main`:
   ```bash
   git fetch origin main
   mkdir -p ~/worktrees
   git worktree add ~/worktrees/<slug> -b antigravity/<slug> origin/main
   ```
3. **Pass explicit `Model` on every `invoke_subagent` call:** in Plan-Execute mode, `Model: "inherit"` inherits the lighter execution-turn model (`flash`). Always pass the explicit model chosen by `genai bootstrap` (`next_tasks[].model.model`):
   - `Model: "pro"` (`worker_complex_model`) for Rust, Wasm, Cloudflare Worker, security/risk, `infra`, `chores`, `evals`, or architecture tasks.
   - `Model: "flash"` (`worker_simple_model`) for localized docs, user-guide, metadata, or copy tasks.
4. Pass the absolute worktree path (`/home/antigravity/worktrees/<slug>`), branch `antigravity/<slug>`, issue path, and any collision boundaries (`hot_files_in_flight`) in the worker prompt.

### Anthropic Claude Code (`workspace_isolation = "session_clone"`)

Follow [genai/docs/claude-orchestration.md](../../../genai/docs/claude-orchestration.md):

1. Start `pr_workers` project threads running [start-a-new-task](../start-a-new-task/SKILL.md) with the selected issue path and `--working`/`--exclude`/`--skip` context.
2. Start `actor_workers` threads (when `g > 0` and forge-writer slots are full) running [run-an-actor](../run-an-actor/SKILL.md), product actors first while product share is below 50%.
3. Select the session model per task (`opus` for `complex`, `sonnet` for `simple`) matching `genai/agents/claude.toml`.

## 5. Monitor reactively and tear down cleanly

1. Wait reactively for worker updates (`send_message` on Antigravity; `list_threads` / `message_coordinator` on Claude). Never busy-poll in a loop.
2. Relay each green, ready-for-review PR or human blocker to Jim using clickable Markdown links for every PR, commit, file, issue, doc, and URL.
3. Never approve your own PR and never turn on auto-merge (`forge/merger` lands all approved green PRs).
4. Once a worker finishes (or is cancelled), tear it down so capacity stays accurate:
   - **Antigravity:** kill the finished subagent via `manage_subagents` (`action: "kill"`) and remove its worktree:
     ```bash
     git worktree remove --force ~/worktrees/<slug>
     git worktree prune
     ```
   - **Claude:** confirm the worker resolved its thread (`set_thread_resolved`).
