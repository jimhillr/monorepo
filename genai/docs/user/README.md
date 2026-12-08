# genai user guide

## Who it's for

Jim, human collaborators, and AI coding agents (Claude Code, Google Gemini/Antigravity, and future vendors) coordinating parallel work across `jimhillr/monorepo`. It gives operators one `/start-orchestrator` workflow and `genai` CLI so any session starts cleanly within forge write budgets and credit limits.

## Getting started

The `genai` workspace compiles with the standard repo Rust toolchain (`cargo` and `mise`):

1. Read the multi-vendor rules in [genai/AGENTS.md](../../AGENTS.md) and the root [AGENTS.md](../../../AGENTS.md).
2. Confirm your session credentials are active (`chores creds setup` and, when no agent key is present, `chores creds login --label <vendor>`; see [standards/docs/runbooks/gemini-setup.md](../../../standards/docs/runbooks/gemini-setup.md) or [standards/docs/runbooks/claude-setup.md](../../../standards/docs/runbooks/claude-setup.md)).
3. Validate the committed vendor profiles:
   ```bash
   cargo run --quiet --manifest-path genai/Cargo.toml -p genai_cli -- agents --check
   ```

## How to bootstrap an orchestrator session

1. Open any session (Gemini/Antigravity or Claude Code) and invoke `/start-orchestrator` (from [start-orchestrator](../../../.agents/skills/start-orchestrator/SKILL.md)), or run:
   ```bash
   cargo run --quiet --manifest-path genai/Cargo.toml -p genai_cli -- bootstrap --fetch
   ```
   (On metered vendors like Claude, pass `--u7 <u7> --days-to-reset <d> --u5 <u5> --working <W>`.)
2. If `genai bootstrap` prints `status: needs_login`, run `chores creds login --label <id>` in the background, open the printed Cloudflare Access approval link, and tap **Approve session**, then re-run `genai bootstrap --fetch`.
3. Review the output:
   - `active_forge_writers` and `conflicting_projects` / `open_pr_issues` show what `jimhillr-agt` PRs are already active.
   - `capacity` gives `pr_workers` (`<= 5 - active_forge_writers`) and `actor_workers` (`<= 4` overflow runs when behind weekly pace).
   - `next_tasks` lists each picked issue paired with its recommended model (`pro`/`opus` for Rust, Wasm, Workers, `infra`, security, or architecture; `flash`/`sonnet` for localized docs and copy).
4. Spawn workers in isolated workspaces (`git worktree` under `~/worktrees/<slug>` on Antigravity; session clones on Claude), passing the explicit model for each task.
5. Once a worker's PR is green and ready for review, tear down the worker thread/subagent and remove any temporary worktree (`git worktree remove --force ~/worktrees/<slug>`).

## How to calculate six-day credit pacing

Run `genai pace` directly to check how many PR and actor threads [genai decision 0001](../decisions/0001-weekly-credit-pacing.md) asks for:

```bash
cargo run --quiet --manifest-path genai/Cargo.toml -p genai_cli -- \
  pace --u7 0.20 --days-to-reset 5.0 --u5 0.30 --working 0 --active-forge-writers 0
```

- `STOP`: `isUsingOverage` or seven-day `rejected` — start 0 threads and alert Jim.
- `HOLD_5H`: five-hour `rejected` or `u5 >= 0.90` — wait for the five-hour reset.
- `AHEAD`: weekly usage `u7` is ahead of `L = min(1, (7 - d) / 6)` — start 0 threads.
- `BEHIND`: starts `n = min(8, max(5, W*) - W)` threads, split into `pr_workers <= 5 - active_forge_writers` and up to `4` `run-an-actor` overflow threads when `g > 0`.

## Getting help

- If a worker hits a forge rate limit, credential expiry, or broken CI on `main`, see [operate/docs/runbooks/incident-response.md](../../../operate/docs/runbooks/incident-response.md) and [chores/README.md](../../../chores/README.md).
- To propose a rule change or update a vendor profile in `genai/agents/`, open an issue file in `genai/issues/` using the [write-issue](../../../.agents/skills/write-issue/SKILL.md) skill or ask Jim in the project chat.
