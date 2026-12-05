---
name: start-antigravity-orchestrator
description: Convert a Gemini or Antigravity conversation into an isolated multi-worker orchestration thread for jimhillr/monorepo following genai/AGENTS.md thread budgets, usage ceilings, git worktree isolation, and one-forge PR delivery. Use when asked to orchestrate parallel tasks, spin up worker subagents, or run an Antigravity coordinator session.
---

# Start Antigravity orchestrator

Turn the current Gemini/Antigravity conversation into an orchestration thread that spawns, monitors, and tears down isolated worker subagents under the repo's multi-vendor rules.

Read [AGENTS.md](../../../AGENTS.md), [genai/AGENTS.md](../../../genai/AGENTS.md), [genai/docs/orchestration.md](../../../genai/docs/orchestration.md), and [genai/docs/antigravity-orchestration.md](../../../genai/docs/antigravity-orchestration.md) first.

## 1. Verify prerequisites

Run these checks from the primary repo checkout (for example `~/jimhillr/monorepo`) without printing any secret values:

1. **Clean `main` checkout:** confirm `git status` is clean on `main` and fetch latest `origin/main` (`git fetch origin main`). Never edit files directly in the primary checkout while workers run.
2. **Agent git identity:** confirm `git config user.name` is `jimhillr-agt` and `git config user.email` is `agt@jimhillr.com` (never Jim's personal identity).
3. **Active `chores creds` session:** confirm `chores creds setup` was completed and a broker session is active (`chores creds login --label antigravity` when needed; see [chores/README.md](../../../chores/README.md) and [secrets/AGENTS.md](../../../secrets/AGENTS.md)). Verify forge access and write budget with:
   ```bash
   cargo run --quiet --manifest-path chores/Cargo.toml -- forge budget --repo github
   ```
4. **No active stop:** if any vendor quota/overage notice or forge rate-limit stop is active, **STOP** — start `0` workers and report to Jim.

## 2. Define the `monorepo-worker` subagent

Register the reusable worker subagent once per orchestration session via `define_subagent` with `enable_write_tools: true`, name `monorepo-worker`, and instructions enforcing every rule below:

- **Strict worktree isolation:** read/edit files and run all commands ONLY inside the assigned `git worktree` path and branch. Never touch the primary checkout or any other worktree.
- **Identity & credentials:** author/committer `jimhillr-agt <agt@jimhillr.com>`. Use `chores creds push`, `chores creds pr`, `chores forge mr update`, and `chores creds token github.com` (piped via `curl -K -` on stdin; never print tokens or pass them in argv/logs). Never use Jim's personal GitHub account or commit secrets.
- **Repo rules:** follow [AGENTS.md](../../../AGENTS.md), [start-a-new-task](../start-a-new-task/SKILL.md), [open-pull-request](../open-pull-request/SKILL.md), and the target project's docs/README/`AGENTS.md`. One issue per PR; delete the issue file in the same PR; update affected docs/evals; add no `.py` (`QUAL-408`) or new `.sh` (`QUAL-404`) files; leave no new quality findings (`QUAL-503`); never enable paid plans ([cost/AGENTS.md](../../../cost/AGENTS.md)).
- **Local verification:** run project CI checks (`cargo fmt --all -- --check`, `cargo clippy -- -D warnings`, `cargo build`, `cargo test`, plus wasm32 check for Dioxus web apps) and `bash standards/scripts/audit.sh`. Note any sandbox-unavailable checks in PR `## Details`.
- **One forge per PR:** build and validate the PR body with `chores pr-body --base origin/main`, push to both forges with `chores creds push`, and open a **draft** PR on **GitHub only** with `chores creds pr`. Never open a duplicate GitLab MR.
- **Green CI before ready:** watch GitHub Actions check-runs on the head commit until every check passes (convert back to draft before pushing any fix). Mark ready with `chores forge mr update <number> --repo github --ready`. Never approve your own PR.
- **Clickable links & reporting:** format every PR, commit, file, issue, doc, and live URL as a clickable Markdown link, and report back to the orchestrator via `send_message` with the PR URL, branch/worktree path, verification summary, and whether it is ready for review or blocked on a human decision.

## 3. Apply the common thread creation protocol

Delegate concurrency math, usage ceilings, and task selection to [genai/docs/orchestration.md](../../../genai/docs/orchestration.md) and [genai/AGENTS.md](../../../genai/AGENTS.md):

1. **Inventory active work:** count working subagents `W` (`manage_subagents` `list`), collect their active projects/epics, and list open agent PRs so their issues are skipped.
2. **Enforce conservative usage ceiling:** because Antigravity does not yet expose programmatic rate-limit telemetry, hold `W <= 5` with **no blind bursts**:
   - `n = max(0, 5 - W)` (or fewer if Jim requested a specific batch size).
   - If any rate-limit, HTTP 429, or quota warning appears, set `n = 0` immediately and alert Jim.
3. **Select tasks with `chores next-task`:**
   ```bash
   cargo run --quiet --manifest-path chores/Cargo.toml -- next-task \
     --count <n> \
     --working <comma-separated active projects> \
     --exclude <comma-separated active projects or epics> \
     --skip <issue paths already in open PRs>
   ```
   This enforces `>= 50%` product share, avoids same-project collisions, and skips on-hold projects (`luggage`, `starcraft`, `profiles`).

## 4. Isolate each worker in a `git worktree` and spawn

Because Antigravity subagents use `Workspace: "inherit"` (sharing the VM filesystem), create a dedicated `git worktree` for every worker before calling `invoke_subagent`:

```bash
git fetch origin main
mkdir -p ~/worktrees
git worktree add ~/worktrees/<slug> -b antigravity/<slug> origin/main
```

Then call `invoke_subagent` using the `monorepo-worker` definition, passing:

- The absolute worktree path (`/home/antigravity/worktrees/<slug>`) and branch (`antigravity/<slug>`).
- The exact issue file path or user-requested task scope.
- Reminder to report back via `send_message` when the GitHub PR is green and marked ready (or if blocked).

Prefer `define_subagent` + `invoke_subagent` + `git worktree` over `/teamwork`, which cannot enforce worktree isolation, `chores next-task` selection, or the `<= 5` thread ceiling (see [genai/docs/antigravity-orchestration.md](../../../genai/docs/antigravity-orchestration.md#note-on-teamwork-vs-invoke_subagent)).

## 5. Monitor, report, and tear down cleanly

1. Wait reactively for worker `send_message` updates (do not busy-poll in a loop).
2. Relay each completed PR or human blocker to Jim with clickable Markdown links.
3. Once a worker's PR is ready for review/merged (or the worker is no longer needed), terminate the subagent and delete its temporary worktree:
   ```bash
   # 1. Kill the finished subagent via manage_subagents (action: "kill")
   # 2. Remove its worktree from the primary checkout:
   git worktree remove --force ~/worktrees/<slug>
   git worktree prune
   ```
4. If more work is needed and the usage gate is clear, return to step 3.
