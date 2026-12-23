---
name: start-antigravity-orchestrator
description: Convert a Gemini or Antigravity conversation into an isolated multi-worker orchestration thread for jimhillr/monorepo using genai bootstrap, six-day credit pacing or conservative at most 5 ceilings, git worktree isolation, explicit Plan-Execute model selection, and one-forge PR delivery. Use when asked to orchestrate parallel tasks, spin up worker subagents, or run an Antigravity coordinator session.
---

# Start Antigravity orchestrator

Turn the current Gemini/Antigravity conversation into an orchestration thread that spawns, monitors, and tears down isolated worker subagents under the repo's multi-vendor rules.

> [!TIP]
> Prefer the unified cross-vendor [start-orchestrator](../start-orchestrator/SKILL.md) skill (`/start-orchestrator`), which runs `genai bootstrap --fetch` to automate vendor detection, auth status, active-PR conflict detection, pacing, task picking, and per-task model selection in one command.

Read [AGENTS.md](../../../AGENTS.md), [genai/AGENTS.md](../../../genai/AGENTS.md), [genai/docs/orchestration.md](../../../genai/docs/orchestration.md), [genai/docs/antigravity-orchestration.md](../../../genai/docs/antigravity-orchestration.md), and [genai/agents/antigravity.toml](../../../genai/agents/antigravity.toml) first.

## 1. Run `genai bootstrap --fetch` and verify prerequisites

Run `genai bootstrap --fetch` from the primary repo checkout (for example `~/jimhillr/monorepo`) without printing any secret values:

```bash
cargo run --quiet --manifest-path genai/Cargo.toml -p genai_cli -- bootstrap --fetch
```

This verifies:

1. **Clean `main` checkout & git identity:** clean working tree on `main` fetched from `origin/main`, with `user.name = jimhillr-agt` and `user.email = agt@jimhillr.com`. Never edit files directly in the primary checkout while workers run.
2. **Active `chores creds` session:** if `status = "needs_login"`, run `chores creds login --label antigravity` in the background, surface the approval URL to Jim for one-tap Cloudflare Access sign-in, wait for exit `0`, and re-run `genai bootstrap --fetch`.
3. **Forge write budget & active PRs:** runs `chores forge budget --repo github`, counts `active_forge_writers` (open `jimhillr-agt` draft PRs updated within 2 hours), and collects `open_pr_issues` + `conflicting_projects` so parallel workers do not collide.
4. **No active stop:** if any vendor quota/overage notice or forge rate-limit stop is active, **STOP** — start `0` workers and report to Jim.

## 2. Define the `monorepo-worker` subagent

Register the reusable worker subagent once per orchestration session via `define_subagent` with `enable_write_tools: true`, name `monorepo-worker`, and instructions enforcing every rule below:

- **Strict worktree isolation:** read/edit files and run all commands ONLY inside the assigned `git worktree` absolute path and branch. Never touch the primary checkout or any other worktree. Run `chores` with `--root <worktree>`.
- **Identity & credentials:** author/committer `jimhillr-agt <agt@jimhillr.com>`. Use `chores creds push`, `chores creds pr` and `chores creds change` for every write (they go through the relay; the GitHub token is read only), and `chores creds token github.com` for reads (piped via `curl -K -` on stdin; never print tokens or pass them in argv/logs). Never use Jim's personal GitHub account or commit secrets.
- **Repo rules:** follow [AGENTS.md](../../../AGENTS.md), [start-a-new-task](../start-a-new-task/SKILL.md), [open-pull-request](../open-pull-request/SKILL.md), and the target project's docs/README/`AGENTS.md`. One issue per PR; delete the issue file in the same PR; update affected docs/evals; add no `.py` (`QUAL-408`) or new `.sh` (`QUAL-404`) files; leave no new quality findings (`QUAL-503`); never enable paid plans ([cost/AGENTS.md](../../../cost/AGENTS.md)).
- **Local verification:** run project CI checks (`cargo fmt --all -- --check`, `cargo clippy -- -D warnings`, `cargo build`, `cargo test`, plus wasm32 check for Dioxus web apps), `chores quality --check --project <project>` for Rust projects, and `bash standards/scripts/audit.sh`. Note any sandbox-unavailable checks in PR `## Details`.
- **One forge per PR:** build and validate the PR body with `chores pr-body --base origin/main`, push to both forges with `chores creds push`, and open a **draft** PR on **GitHub only** with `chores creds pr`. Never open a duplicate GitLab MR.
- **Green CI before ready:** watch GitHub Actions check-runs on the head commit until every check passes (convert back to draft before pushing any fix). Mark ready with `chores creds change update <branch> --ready`. Never approve your own PR or enable auto-merge.
- **Clickable links & reporting:** format every PR, commit, file, issue, doc, and live URL as a clickable Markdown link, and report back to the orchestrator via `send_message` with the PR URL, branch/worktree path, verification summary, and whether it is ready for review or blocked on a human decision.

## 3. Apply pacing, forge-writer cap (`<= 5`), and actor overflow

Follow [genai/docs/orchestration.md](../../../genai/docs/orchestration.md), [genai/AGENTS.md](../../../genai/AGENTS.md), and [genai decision 0001](../../../genai/docs/decisions/0001-weekly-credit-pacing.md):

1. **Inventory active work:** count working subagents `W` (`manage_subagents` `list`), collect their active projects/epics, and inspect `active_forge_writers` from `genai bootstrap`.
2. **Compute worker budget:**
   - **Conservative ceiling (default when usage telemetry is unreadable):** hold `W <= 5` and `active_forge_writers <= 5` with **no blind bursts**, giving `pr_workers = max(0, 5 - max(active_forge_writers, W))` (or fewer if Jim requested a smaller batch).
   - **6-day pacing when `(u7, d)` are provided (`genai pace` / `genai bootstrap --u7 <u7> --days-to-reset <d>`):** computes `L = min(1, (7 - d) / 6)` and `g = L - u7` (`HOLD_5H` on `u5 >= 0.90` or rejected, `STOP` on overage/rejected, `AHEAD` = 0, `BEHIND` = `n = min(8, max(5, W*) - W)`). At most `max(0, 5 - active_forge_writers)` become PR workers (`[budgets] threads = 5` in [standards/reviewers.toml](../../../standards/reviewers.toml)); up to `4` remaining slots when `g > 0` may run read-only [run-an-actor](../run-an-actor/SKILL.md) audits.
   - **Hard stop:** if any rate-limit, HTTP 429, or quota warning appears, set `n = 0` immediately and alert Jim.
3. **Select tasks with `chores next-task` (automatically run by `genai bootstrap`):**
   ```bash
   cargo run --quiet --manifest-path chores/Cargo.toml -- next-task \
     --count <pr_workers> \
     --working <comma-separated active projects> \
     --exclude <comma-separated active projects or epics> \
     --skip <issue paths already in open PRs>
   ```
   This enforces `>= 50%` product share, avoids same-project collisions, and skips on-hold projects (`luggage`, `starcraft`, `profiles`).

## 4. Isolate each worker in a `git worktree` and pass explicit `Model`

Because Antigravity subagents use `Workspace: "inherit"` (sharing the VM filesystem), create a dedicated `git worktree` for every worker before calling `invoke_subagent`:

```bash
git fetch origin main
mkdir -p ~/worktrees
git worktree add ~/worktrees/<slug> -b antigravity/<slug> origin/main
```

**Explicit Plan-Execute `Model` rule (`genai/agents/antigravity.toml`):** in Plan-Execute mode, `invoke_subagent` `Model: "inherit"` inherits the lighter execution-turn model (`flash`). Never pass `Model: "inherit"`:

- Pass **`Model: "pro"`** for Rust, Wasm, Cloudflare Worker, security/risk, `infra`, `chores`, `evals`, or architecture tasks (`worker_complex_model`).
- Pass **`Model: "flash"`** for localized docs, user-guide, metadata, or copy tasks (`worker_simple_model`).

`genai bootstrap` prints the recommended `pro` vs `flash` model next to every candidate task. Pass in the `invoke_subagent` prompt:

- The absolute worktree path (`/home/antigravity/worktrees/<slug>`) and branch (`antigravity/<slug>`).
- The exact issue file path or user-requested task scope.
- Reminder to report back via `send_message` when the GitHub PR is green and marked ready (or if blocked).

Prefer `define_subagent` + `invoke_subagent` + `git worktree` over `/teamwork`, which cannot enforce worktree isolation, `chores next-task` selection, explicit `Model` routing, or the `<= 5` forge-writer ceiling (see [genai/docs/antigravity-orchestration.md](../../../genai/docs/antigravity-orchestration.md#note-on-teamwork-vs-invoke_subagent)).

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
4. If more work is needed and the usage gate is clear, return to step 1.
