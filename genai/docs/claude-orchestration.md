# Claude Code orchestration adapter

This document specifies how an Anthropic Claude Code coordinator session orchestrates parallel work for `jimhillr/monorepo`, plugging into [genai/AGENTS.md](../AGENTS.md), the **Common Thread Creation Protocol** in [docs/orchestration.md](orchestration.md), and its profile in [genai/agents/claude.toml](../../agents/claude.toml). The unified startup procedure lives in [start-orchestrator](../../.agents/skills/start-orchestrator/SKILL.md).

## Why Claude has a dedicated adapter

Claude Code sessions differ from Gemini/Antigravity sessions in four ways captured in [genai/agents/claude.toml](../../agents/claude.toml):

1. **Standing project coordinator + hourly pacer:** the Monorepo project in `claude.ai` runs a coordinator session paired with the hourly "Weekly credit pacer" scheduled task ([standards/docs/scheduled-tasks/weekly-credit-pacer.md](../../standards/docs/scheduled-tasks/weekly-credit-pacer.md)).
2. **Programmatic rolling-window telemetry (`telemetry_mode = "metered"`):** every session's `rate_limit_event` stream (`list_events` with `kinds: ["rate_limit_event"]`) exposes `unifiedWindows.five_hour`, `unifiedWindows.seven_day`, and `isUsingOverage`.
3. **Ephemeral session clones (`workspace_isolation = "session_clone"`):** each spawned project thread runs in its own sandboxed clone, so workers do not share a filesystem or require `git worktree` directories.
4. **GitHub App + `chores creds` (`auth_method = "github_app_and_creds"`):** threads act as `jimhillr-agt` via the Claude GitHub App connector and `chores creds`.

## Prerequisites

Before starting worker threads:

1. **Monorepo project & connectors:** configured per [standards/docs/runbooks/claude-setup.md](../../standards/docs/runbooks/claude-setup.md) (`jimhillr-agt` identity, GitHub connector, read-only Cloudflare connector).
2. **Read usage telemetry:** call `list_events` (`kinds: ["rate_limit_event"]`) to obtain seven-day utilization `u7`, days to reset `d`, five-hour utilization `u5`, window statuses, and `isUsingOverage`.
3. **Run `genai bootstrap`:**
   ```bash
   cargo run --quiet --manifest-path genai/Cargo.toml -p genai_cli -- \
     bootstrap --agent claude --fetch \
     --u7 <u7> --days-to-reset <d> --u5 <u5> --working <W>
   ```

## Step 1: Six-day pacing & worker split

Claude applies [genai decision 0001](decisions/0001-weekly-credit-pacing.md) via `genai pace` / `genai bootstrap`:

- **`STOP`:** `isUsingOverage` is `true` or `seven_day` status is `rejected` -> start `0` threads and alert Jim.
- **`HOLD_5H`:** `five_hour` status is `rejected` or `u5 >= 0.90` -> start `0` threads until the five-hour reset.
- **`AHEAD` (`g = L - u7 < 0`, where `L = min(1, (7 - d) / 6)`):** start `0` threads (no floor threads).
- **`BEHIND` (`g >= 0`):** compute `W* = ceil((1/144 + g/12) / t7)` and `n = max(0, min(8, max(5, W*) - W))`.
  - **`pr_workers`:** at most `max(0, 5 - active_forge_writers)` (enforcing `[budgets] threads = 5` in [standards/reviewers.toml](../../standards/reviewers.toml)).
  - **`actor_workers`:** when `g > 0` and `n > pr_workers`, start up to `min(4, n - pr_workers)` read-only [run-an-actor](../../.agents/skills/run-an-actor/SKILL.md) runs into `/mnt/project-files/audits/inbox/`, product actors first while product share is under 50%.

## Step 2: Explicit per-task model selection

From [genai/agents/claude.toml](../../agents/claude.toml):

- **Orchestrator turns:** `opus` for planning (`orchestrator_planning_model`), `sonnet` for routine execution (`orchestrator_execution_model`).
- **Worker threads:** pass `opus` (`worker_complex_model`) for multi-crate Rust, Wasm, Workers, `infra`, `secrets`, `risk`, `chores`, `evals`, or architecture work; pass `sonnet` (`worker_simple_model`) for localized docs, user guides, metadata, and copy updates. `genai bootstrap` recommends the model per picked issue.

## Step 3: Spawn, monitor, and resolve

1. **Spawn `pr_workers`:** start each thread with [start-a-new-task](../../.agents/skills/start-a-new-task/SKILL.md), the issue path from `genai bootstrap`, and the assigned model.
2. **Spawn `actor_workers`:** start read-only actor runs with [run-an-actor](../../.agents/skills/run-an-actor/SKILL.md) (no forge writes, `AUD-001`..`AUD-007`).
3. **Monitor & report:** track active working threads via `list_threads`, relay green ready-for-review PRs or human blockers to Jim with clickable Markdown links, and let workers resolve their own threads (`set_thread_resolved`) once their PR is ready for review.
