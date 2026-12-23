# Gemini/Antigravity orchestration adapter

This document specifies how a Google Gemini / Antigravity conversation becomes a compliant orchestrator for `jimhillr/monorepo`, plugging into the shared rules in [genai/AGENTS.md](../AGENTS.md), the **Common Thread Creation Protocol** in [docs/orchestration.md](orchestration.md), and its profile in [genai/agents/antigravity.toml](../agents/antigravity.toml). The runnable procedures are packaged in [start-orchestrator](../../.agents/skills/start-orchestrator/SKILL.md) and [start-antigravity-orchestrator](../../.agents/skills/start-antigravity-orchestrator/SKILL.md).

## Why Antigravity needs a dedicated startup adapter

Unlike Claude's project coordinator (which has a standing project thread, per-thread ephemeral clones, and readable `rate_limit_event` telemetry), an Antigravity session has three distinct traits captured in [genai/agents/antigravity.toml](../agents/antigravity.toml):

1. **Conversation-first startup:** there is no pre-existing coordinator thread or hourly scheduled credit-window job; any Antigravity conversation in the VM can be promoted into an orchestration thread on demand via `/start-orchestrator` or `genai bootstrap --fetch`.
2. **Shared VM filesystem (`workspace_isolation = "git_worktree"`):** subagents spawned with `invoke_subagent` share the orchestrator's VM filesystem. Without explicit `git worktree` isolation, parallel workers would overwrite each other's files, branches, and `git index`.
3. **Plan-Execute model inheritance (`inherit_caveat`) & manual/conservative telemetry:** in Plan-Execute mode, `invoke_subagent` `Model: "inherit"` inherits the lighter execution-turn model (`flash`), so workers must pass explicit `Model: "pro"` or `Model: "flash"`. Because rate-limit telemetry is not programmatically readable yet, the orchestrator operates in **Conservative mode** (`<= 5` working threads, `max(0, 5 - active_forge_writers)`) unless `(u7, d)` are passed manually for 6-day pacing.

## Prerequisites

Before spawning any worker, verify on the VM (automated by `genai bootstrap --fetch`):

1. **Repository checkout:** the primary checkout (for example `~/jimhillr/monorepo`) is clean on `main` and fetched from `origin/main` (`git fetch origin main`). The orchestrator never edits files directly in the primary checkout while workers are running.
2. **Agent git identity:** `~/.gitconfig` sets author and committer to `jimhillr-agt <agt@jimhillr.com>` (never Jim's personal name or email).
3. **Forge credentials session:** `chores creds setup` has been run and a secrets session is active via `chores creds login --label antigravity` (see [standards/docs/runbooks/gemini-setup.md](../../standards/docs/runbooks/gemini-setup.md), [chores/README.md](../../chores/README.md), and [secrets/AGENTS.md](../../secrets/AGENTS.md)). When `genai bootstrap` reports `status = "needs_login"`, launch `chores creds login --label antigravity` in the background and show Jim the one-tap approval URL.
4. **Tooling & skills available:** `cargo`, `chores`, `genai`, and the `~/.agents/skills` symlink are configured by `/home/antigravity/env-setup.sh` so workers can run Rust checks, `chores quality --check`, and `bash standards/scripts/audit.sh`.

## Step 1: Define the `monorepo-worker` subagent

Register a single reusable subagent type once per orchestration session via `define_subagent` with `enable_write_tools: true` and name `monorepo-worker`. Its system instructions enforce the strict worker contract:

- **Worktree isolation:** work **only** inside the assigned `git worktree` absolute path and branch. Never read/modify the primary checkout or any other worker's worktree. Run `chores` with `Cwd` set to the assigned worktree (or `--root <worktree>`).
- **Identity & credentials:** commit as `jimhillr-agt <agt@jimhillr.com>`. Use `chores creds push`, `chores creds pr` and `chores creds change` for every write (they go through the relay; the GitHub token is read only), and `chores creds token github.com` for reads (piped via `curl -K -` on stdin — never print tokens or pass them in argv/logs). Never use Jim's personal GitHub token or commit secrets.
- **Repo standards:** read root [AGENTS.md](../../AGENTS.md), [start-a-new-task](../../.agents/skills/start-a-new-task/SKILL.md), [open-pull-request](../../.agents/skills/open-pull-request/SKILL.md), and the target project's docs/README/`AGENTS.md` before editing. One issue per PR; delete the issue file in the same PR; update affected docs/evals; add no `.py` (`QUAL-408`) or new `.sh` (`QUAL-404`) files; leave no new quality findings (`QUAL-503`); never enable paid plans ([cost/AGENTS.md](../../cost/AGENTS.md)).
- **Local verification:** run project CI checks (`cargo fmt --all -- --check`, `cargo clippy -- -D warnings`, `cargo build`, `cargo test`, plus wasm32 check for Dioxus web apps), `chores quality --check --project <project>` for Rust projects, and `bash standards/scripts/audit.sh`. Record any sandbox-unavailable checks (such as Playwright when `registry.npmjs.org` is blocked) in PR `## Details`.
- **One forge per PR:** build and validate the PR body with `chores pr-body --base origin/main`, push to both forges with `chores creds push`, and open a **draft** PR on **GitHub only** with `chores creds pr`. Never open a duplicate GitLab MR.
- **CI green before ready:** poll/watch GitHub Actions check-runs on the PR head commit until every check passes. Convert back to draft before pushing any fix. Once green and the checklist is met, mark ready via `chores creds change update <branch> --ready`. Never approve your own PR or turn on auto-merge.
- **Clickable links & reporting:** use clickable Markdown links for every PR, commit, file, issue, doc, and URL, and report back to the orchestrator via `send_message` with the PR URL, branch/worktree path, verification summary, and ready/blocked status.

## Step 2: Worktree isolation, explicit `Model`, and lifecycle

Because Antigravity subagents inherit the VM filesystem (`Workspace: "inherit"`), every worker gets its own `git worktree` and branch before `invoke_subagent` is called, and every `invoke_subagent` call passes an explicit `Model`.

Each worker follows a strict worktree lifecycle from creation on fresh `origin/main` through subagent execution to forced removal after handoff.

```mermaid
flowchart LR
  accTitle: Antigravity worker worktree lifecycle
  accDescr: The orchestrator fetches origin/main, creates a dedicated git worktree, spawns a monorepo-worker subagent with explicit pro or flash model, waits for a ready PR via send_message, kills the subagent, and removes the worktree.
  fetch["git fetch origin main"] --> add["git worktree add ~/worktrees/<slug>"]
  add --> spawn["invoke_subagent (Model=pro|flash)"]
  spawn --> msg["Worker sends PR ready via send_message"]
  msg --> kill["manage_subagents kill"]
  kill --> rm["git worktree remove --force"]
```

### Creating a worktree and choosing `Model`

From the primary checkout (e.g. `~/jimhillr/monorepo`):

```bash
git fetch origin main
mkdir -p ~/worktrees
git worktree add ~/worktrees/<slug> -b antigravity/<slug> origin/main
```

Pass `/home/antigravity/worktrees/<slug>`, `antigravity/<slug>`, and the issue file path or exact scope to `invoke_subagent`, with explicit `Model`:

- **`Model: "pro"`** (`worker_complex_model`) for Rust, Wasm, Cloudflare Worker, `infra`, `secrets`, `risk`, `chores`, `evals`, or architecture tasks.
- **`Model: "flash"`** (`worker_simple_model`) for localized docs, user-guide, metadata, or copy tasks.

### Tearing down a worker and worktree

Once a worker reports its PR is green and marked ready for review (or when a worker is cancelled or no longer needed):

1. Terminate the subagent with `manage_subagents` (`action: "kill"`, targeting the worker's conversation ID) so it does not linger in active counts.
2. Remove the worktree from the primary checkout:
   ```bash
   git worktree remove --force ~/worktrees/<slug>
   git worktree prune
   ```
3. Optionally delete the local branch once pushed (`git branch -D antigravity/<slug>` — never delete remote branches by hand; `all-delete-branches.yml` handles remote cleanup).

## Step 3: Conservative ceiling vs 6-day pacing

Antigravity does not currently provide programmatic rate-limit or credit-window telemetry (unlike Claude's `rate_limit_event` stream):

- **Default Conservative mode (`W <= 5` and `active_forge_writers <= 5`):** treat `5` as both the baseline target and hard ceiling (`pr_workers = max(0, 5 - max(active_forge_writers, W))`), with **no blind bursts**.
- **Manual 6-day pacing (`genai pace` / `genai bootstrap --u7 ... --days-to-reset ...`):** when `(u7, d)` are supplied, `genai` applies [genai decision 0001](decisions/0001-weekly-credit-pacing.md), capping `pr_workers` at `max(0, 5 - active_forge_writers)` (`[budgets] threads = 5`) and allowing up to `4` read-only `run-an-actor` overflow threads when `g > 0`.
- **Immediate hard stop:** if the orchestrator or any worker encounters a quota error, HTTP 429, rate-limit warning, or prompt to upgrade to paid usage, stop spawning new subagents (`n = 0`), never enable paid overages ([cost/AGENTS.md](../../cost/AGENTS.md)), and report the stop to Jim.
- **Product share & task selection:** `genai bootstrap` automatically invokes `chores next-task --count <n> --working <active-projects> --exclude <active-projects> --skip <open-pr-issues>` per [docs/orchestration.md](orchestration.md).

## Note on `/teamwork` vs `invoke_subagent`

Antigravity exposes a user-facing `/teamwork` slash command for ad-hoc multi-agent collaboration, alongside programmatic subagent tools (`define_subagent`, `invoke_subagent`, `manage_subagents`).

- **Use `define_subagent` + `invoke_subagent` + `git worktree` for monorepo orchestration.** Programmatic orchestration lets the orchestrator enforce:
  - exact `git worktree` isolation per worker (preventing shared-filesystem races),
  - explicit per-task `Model: "pro" | "flash"` routing instead of Plan-Execute `inherit` degradation,
  - the `monorepo-worker` identity, credential, and one-forge PR contract,
  - `chores next-task` priority and `>= 50%` product-share selection,
  - the `<= 5` forge-writer ceiling and clean teardown.
- **Do not rely on `/teamwork` as a substitute for the adapter.** `/teamwork` is a human-invoked UI shortcut that agents cannot invoke programmatically and that does not automatically provision per-worker `git worktree`s or check `chores next-task` and `standards/reviewers.toml` budgets.
