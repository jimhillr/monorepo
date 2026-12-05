# genai: agent rules

Rules the `genai` domain owns: multi-vendor AI coding agent orchestration, thread counts, usage ceilings, task selection, handoff and cleanup. They apply to every AI coding agent working in this repository regardless of vendor (Anthropic Claude, Google Gemini/Antigravity, or future vendors). The root [AGENTS.md](../AGENTS.md) and [cost/AGENTS.md](../cost/AGENTS.md) still apply.

## Rules

- **Thread count and concurrency.**
  - **Baseline floor:** keep **5 working threads** active when workable issues exist, aligned with `[budgets] threads = 5` in [standards/reviewers.toml](../standards/reviewers.toml).
  - **Burst cap:** at most **8 new threads per run**, allowed **only** when the vendor provides readable rolling-window usage telemetry that justifies the burst.
  - **Open threads waiting on Jim:** no cap on open/idle threads waiting on human review or answers (idle threads burn no credits).
  - **Forge write budgets:** every vendor shares the repository's forge write budgets in [standards/reviewers.toml](../standards/reviewers.toml) (`threads = 5` concurrent writers per host, `prs_per_day = 20`, `gitlab_prs_per_day = 30`, `writes_per_hour = 150`, hard stop on any rate-limit response).
- **Usage ceilings and overage stop (hard stop wins).**
  - **Hard stop on overage or rate-limit:** if any session or API call reports overage usage (`isUsingOverage`, paid/extra usage) or a quota/rate-limit rejection (`rejected`, HTTP 429, or vendor quota exhaustion), start **0 new threads**, let running threads finish their current step safely (stopping writes to any rate-limited forge), never turn on paid overages ([cost/AGENTS.md](../cost/AGENTS.md)), and alert Jim immediately. This overrides the 5-thread floor.
  - **Metered vendors (rolling-window telemetry readable — Claude today):** follow [decision 0013](../standards/docs/decisions/0013-credit-window-scheduler.md): target **95%** of the rolling five-hour window, burst when projected end-of-window utilization `p < 0.85` (`n = ceil((0.95 - p) / (t * max(h, 0.5)))`, capped at 8), hold (`n = 0`, skipping floor threads too) if projected usage would hit 100% more than 1 hour before reset (`p > 1.0` and `h > 1`, or `u5 + r * (h - 1) > 1.0`), and suppress bursts (floor only) when the weekly guard triggers (`u7 > e + 0.15` where `e = 1 - d / 7` and `d > 0.5`).
  - **Unmetered vendors (no programmatic rate-limit telemetry — Gemini/Antigravity today):** enforce a **conservative ceiling of `<= 5` working threads**, never burst blindly, and stop immediately on any rate-limit or quota warning.
- **Product share `>= 50%` (Jim, 2026-11-28).** Always pick work for new threads through `chores next-task`:
  ```bash
  cargo run --quiet --manifest-path chores/Cargo.toml -- next-task \
    --count <n> \
    --working <comma-separated active projects> \
    --exclude <comma-separated active projects or epics> \
    --skip <issue paths already in open PRs>
  ```
  This keeps at least half of agent effort on product-plane projects (`docs/project.toml` `tier = "product"` / `plane = "product"`), spreads work one project per thread, and skips on-hold projects (`luggage`, `starcraft`, `profiles`).
- **One issue per thread, isolated workspace, one forge per PR.**
  - Every spawned worker completes exactly one issue following [start-a-new-task](../.agents/skills/start-a-new-task/SKILL.md) and [open-pull-request](../.agents/skills/open-pull-request/SKILL.md), deleting the issue file in the same PR.
  - Every worker operates inside its own isolated workspace (dedicated session clone or dedicated `git worktree`), never editing another worker's directory or the orchestrator's clean `main` checkout.
  - Commits always use the agent identity (`jimhillr-agt <agt@jimhillr.com>` via `chores creds`), never Jim's personal account or token.
  - Push the branch to both forges with `chores creds push`, open a **draft** PR on **one forge only** (GitHub by default via `chores creds pr`), wait until every PR CI check on the head commit is green, then mark ready with `chores forge mr update <number> --repo github --ready`. Never approve your own PR.
- **Clean teardown and never idle without saying why.**
  - Before going quiet, a thread posts what it is waiting on and when it expects to continue.
  - Once a worker's PR is ready for review or merged (or the worker is no longer needed), the orchestrator closes/kills the worker thread or subagent and removes any temporary `git worktree` so stale threads and directories do not accumulate.
- **Clickable links everywhere (Jim, 2026-12-02).** Every reference to a PR, commit, file, issue, doc or live URL in agent updates, handoffs, PR descriptions and reports to Jim must be a clickable Markdown link.
- **Vendor adapters plug into the shared protocol.** Follow the common six-step thread creation protocol in [docs/orchestration.md](docs/orchestration.md). Vendor-specific startup and tooling live in their own adapter docs (for Antigravity, see [docs/antigravity-orchestration.md](docs/antigravity-orchestration.md) and [start-antigravity-orchestrator](../.agents/skills/start-antigravity-orchestrator/SKILL.md)).
