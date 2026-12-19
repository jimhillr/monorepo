# Agent capability and model profiles

One TOML file per supported AI coding agent vendor (`<id>.toml`), read by the `genai` admin CLI (`genai agents`, `genai bootstrap`) and the unified [start-orchestrator](../../.agents/skills/start-orchestrator/SKILL.md) skill.

Keeping one file per vendor follows the repo's [small-files rule](../../AGENTS.md#ground-rules) so adding or tuning a vendor profile does not collide with parallel PRs.

## Schema

Every `<id>.toml` file uses strict fields (`deny_unknown_fields` in `genai_model::profile`):

### Top-level fields

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | string | Lowercase identifier matching the file stem (`antigravity`, `claude`). |
| `display_name` | string | Human-readable vendor and harness name. |
| `status` | enum | `active`, `experimental`, or `deprecated`. |
| `last_reviewed` | string | `YYYY-MM-DD` date the profile was last checked against the vendor harness. |
| `adapter_doc` | string | Repo-relative path to the vendor adapter guide (must exist on disk). |
| `startup_skill` | string | Repo-relative path to the startup skill (`SKILL.md`, must exist on disk). |

### `[models]`

| Field | Type | Meaning |
| --- | --- | --- |
| `orchestrator_mode` | string | Coordinator mode in that vendor's harness (`plan-execute`, `project-coordinator`). |
| `orchestrator_planning_model` | string | Reasoning model for orchestration planning turns. |
| `orchestrator_execution_model` | string | Execution-turn model when the harness separates planning and execution. |
| `worker_complex_model` | string | Explicit worker model for Rust, Wasm, Cloudflare Workers, security/risk, `infra`, `chores`, `evals`, or architecture tasks. |
| `worker_simple_model` | string | Explicit worker model for localized docs, user-guide, metadata, or copy tasks. |
| `inherit_caveat` | string | Why workers must pass an explicit model instead of relying on default inheritance. |

### `[capabilities]`

| Field | Type | Meaning |
| --- | --- | --- |
| `telemetry_mode` | enum | `metered` (rolling windows readable programmatically) or `manual_or_conservative` (no programmatic quota API; use manual `(u7, d)` args or `<= 5` ceiling). |
| `supports_six_day_pacing` | bool | Whether the vendor can apply [genai decision 0001](../docs/decisions/0001-weekly-credit-pacing.md) 6-day pacing when usage numbers are available. |
| `workspace_isolation` | enum | `git_worktree` (shared VM filesystem; isolate workers via `git worktree`) or `session_clone` (ephemeral per-thread clone). |
| `auth_method` | enum | `secrets_device_login` (`chores creds login`) or `github_app_and_creds` (GitHub App + `chores creds`). |
| `forge_writer_cap` | integer | Maximum concurrent forge-writing threads (`1..=5`, must not exceed `[budgets] threads` in [standards/reviewers.toml](../../standards/reviewers.toml)). |
| `actor_overflow_cap` | integer | Maximum `run-an-actor` overflow threads per cycle when behind weekly pace (`0..=4`). |
| `skill_discovery_path` | string | Path where the vendor harness discovers Agent Skills. |

## Review checklist

When updating an existing profile or adding a new vendor:

1. Confirm vendor approval and budget with Jim first ([cost/AGENTS.md](../../cost/AGENTS.md)) before adding a new vendor.
2. Verify `models.*` names against the vendor's current model picker and `inherit_caveat` against actual subagent inheritance behavior.
3. Verify `telemetry_mode` and `supports_six_day_pacing` against whether rolling-window usage is programmatically readable, manually passed, or conservative-only.
4. Confirm `forge_writer_cap <= 5` (`standards/reviewers.toml`) and `actor_overflow_cap <= 4`.
5. Update `last_reviewed` to today's `YYYY-MM-DD` date and update the matching adapter doc (`genai/docs/<id>-orchestration.md`).
6. Run validation:
   ```bash
   cargo run --quiet --manifest-path genai/Cargo.toml -p genai_cli -- agents --check
   ```
