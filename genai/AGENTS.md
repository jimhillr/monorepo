# genai: agent rules

Rules the `genai` domain owns: multi-vendor AI coding agent orchestration, thread counts, usage ceilings, capability profiles (`genai/agents/*.toml`), the `genai` admin CLI (`agents`, `pace`, `bootstrap`), task selection, model routing, handoff, and cleanup. They apply to every AI coding agent working in this repository regardless of vendor (Anthropic Claude, Google Gemini/Antigravity, or future vendors). The root [AGENTS.md](../AGENTS.md) and [cost/AGENTS.md](../cost/AGENTS.md) still apply.

## Rules

- **Thread count and concurrency.**
  - **Baseline floor:** keep **5 working threads** active when workable issues exist and, on metered vendors, the week is behind its pace line, aligned with `[budgets] threads = 5` in [standards/reviewers.toml](../standards/reviewers.toml).
  - **Burst cap:** at most **8 new threads per run**, allowed **only** when the vendor provides readable rolling-window usage telemetry that justifies the burst.
  - **Open threads waiting on Jim:** no cap on open/idle threads waiting on human review or answers (idle threads burn no credits).
  - **Forge write budgets:** every vendor shares the repository's forge write budgets in [standards/reviewers.toml](../standards/reviewers.toml) (`threads = 5` concurrent writers per host, `prs_per_day = 20`, `gitlab_prs_per_day = 30`, `writes_per_hour = 150`, hard stop on any rate-limit response).
- **Usage ceilings and overage stop (hard stop wins).**
  - **Hard stop on overage or rate-limit:** if any session or API call reports overage usage (`isUsingOverage`, paid/extra usage) or a quota/rate-limit rejection (`rejected`, HTTP 429, or vendor quota exhaustion), start **0 new threads**, let running threads finish their current step safely (stopping writes to any rate-limited forge), never turn on paid overages ([cost/AGENTS.md](../cost/AGENTS.md)), and alert Jim immediately. This overrides the 5-thread floor.
  - **Metered vendors (rolling-window telemetry readable — Claude today):** follow [genai decision 0001](docs/decisions/0001-weekly-credit-pacing.md) (Jim, 2026-12-05: use the weekly credits up in about 6 days, don't worry about the hourly ones; computed deterministically by `genai pace` and `genai bootstrap`): start threads only while seven-day use `u7` is behind the line `L = min(1, (7 - d) / 6)`, then `n = max(0, min(8, max(5, W*) - W))` with `W* = ceil((1/144 + g/12) / t7)` and `g = L - u7`; ahead of the line `n = 0` (no floor threads); the five-hour window is only a hard stop (`rejected` or `u5 >= 0.90`: `n = 0` until its reset).
  - **Unmetered vendors (no programmatic rate-limit telemetry — Gemini/Antigravity today):** enforce a **conservative ceiling of `<= 5` working threads**, never burst blindly, and stop immediately on any rate-limit or quota warning. When `(u7, d)` are passed explicitly, `genai pace` applies the same 6-day pacing formula with `[budgets] threads = 5` and up to `4` `run-an-actor` overflow threads when `g > 0`.
- **Per-agent capability profiles and explicit model routing.**
  - Every vendor's capabilities, auth method, workspace isolation, and model names live in [genai/agents/](agents/README.md) (`<id>.toml`), validated by `genai agents --check`.
  - Workers always receive an explicit model (`worker_complex_model` such as `pro` / `opus` for Rust, Wasm, Worker, security/risk, `infra`, `chores`, `evals`, and architecture tasks; `worker_simple_model` such as `flash` / `sonnet` for localized docs, user-guide, metadata, and copy tasks). Never leave Antigravity Plan-Execute workers on `Model: "inherit"`, which inherits the lighter execution-turn model (`flash`).
- **Product share `>= 50%` (Jim, 2026-11-28).** Always pick work for new threads through `chores next-task`:
  ```bash
  cargo run --quiet --manifest-path chores/Cargo.toml -- next-task \
    --count <n> \
    --working <comma-separated active projects> \
    --exclude <comma-separated active projects or epics> \
    --skip <issue paths already in open PRs>
  ```
  This keeps at least half of agent effort on product-plane projects (`plane = "product"` in `docs/project.toml`), spreads work one project per thread, and follows Jim's priorities in [priorities.toml](priorities.toml) ([format](docs/priorities.md)): focus projects first, `low` ones only for priority fixes, `hold` ones never. `chores priorities` shows the table. Orchestrator sessions start with [start-orchestrator](../.agents/skills/start-orchestrator/SKILL.md) and `genai bootstrap --fetch`, which calls `chores next-task` this way. Change the file only by a PR that quotes Jim; only a human approval lands it.
- **Several to-dos of one project per thread, isolated workspace, one forge per PR.**
  - Every spawned worker completes its pick and the to-dos `chores next-task` names with it (one project, one PR; Jim, 2026-12-30: "we should try to do more than 1 todo per PR") following [start-a-new-task](../.agents/skills/start-a-new-task/SKILL.md) and [open-pull-request](../.agents/skills/open-pull-request/SKILL.md), deleting each finished to-do's file in that PR.
  - Every worker operates inside its own isolated workspace (dedicated session clone or dedicated `git worktree`), never editing another worker's directory or the orchestrator's clean `main` checkout.
  - Commits always use the agent identity (`jimhillr-agt <agt@jimhillr.com>` via `chores creds`), never Jim's personal account or token.
  - Push the branch to both forges with `chores creds push`, open a **draft** PR on **one forge only** (GitHub by default via `chores creds pr`), wait until every PR CI check on the head commit is green, then mark ready with `chores forge mr update <number> --repo github --ready`. Never approve your own PR or enable auto-merge.
- **Clean teardown and never idle without saying why.**
  - Before going quiet, a thread posts what it is waiting on and when it expects to continue.
  - Once a worker's PR is ready for review or merged (or the worker is no longer needed), the orchestrator closes/kills the worker thread or subagent and removes any temporary `git worktree` so stale threads and directories do not accumulate.
- **Clickable links everywhere (Jim, 2026-12-02).** Every reference to a PR, commit, file, issue, doc or live URL in agent updates, handoffs, PR descriptions and reports to Jim must be a clickable Markdown link.
- **Vendor adapters plug into the shared protocol.** Follow the common six-step thread creation protocol in [docs/orchestration.md](docs/orchestration.md). Vendor-specific adapters live in [docs/antigravity-orchestration.md](docs/antigravity-orchestration.md) and [docs/claude-orchestration.md](docs/claude-orchestration.md).
