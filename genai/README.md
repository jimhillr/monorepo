# genai

A dev-plane domain (`plane = "dev"`, `kind = "tooling"`) that owns multi-vendor AI coding agent orchestration, capability profiles, six-day credit pacing, thread-count rules, vendor adapters, and the `genai` admin CLI (`genai_model` + `genai_cli`) for `jimhillr/monorepo`.

**Why it is named `genai`:** work in this repository is carried out by multiple generative AI coding agent vendors (Anthropic's Claude Code, Google's Gemini/Antigravity, and future vendors). Naming the domain `genai` instead of a single vendor keeps orchestration policies, budgets, CLI tooling, and skills vendor-neutral while letting each vendor plug in a small profile and adapter.

## Admin CLI (`genai`)

Run from anywhere in the repo via `cargo run --quiet --manifest-path genai/Cargo.toml -p genai_cli -- <command>`:

- `genai agents [--check] [--agent <id>] [--json]` — list and validate per-vendor capability & model profiles in [agents/](agents/README.md).
- `genai pace --u7 <0..1> --days-to-reset <f64> [--u5 <0..1>] [--working <W>] [--active-forge-writers <N>] [--json]` — compute six-day pacing (`genai decision 0001`) and split capacity into `pr_workers` (`<= 5 - active_forge_writers`) and `actor_workers` (`<= 4` when `g > 0`).
- `genai bootstrap [--agent auto|antigravity|claude] [--u7 <f64> --days-to-reset <f64>] [--u5 <f64>] [--working <W>] [--fetch] [--offline] [--json]` — detect vendor, verify repo/git identity and `chores creds`, fetch & inspect open PRs, compute pacing/forge slots, and pick `chores next-task` issues paired with recommended worker models.

## Docs and adapters

- Agent rules (all vendors): [AGENTS.md](AGENTS.md)
- Per-agent capability & model profiles: [agents/README.md](agents/README.md) ([antigravity.toml](agents/antigravity.toml), [claude.toml](agents/claude.toml))
- Unified startup skill: [start-orchestrator](../.agents/skills/start-orchestrator/SKILL.md)
- Common thread creation protocol & vendor adapter matrix: [docs/orchestration.md](docs/orchestration.md)
- Gemini/Antigravity adapter & skill: [docs/antigravity-orchestration.md](docs/antigravity-orchestration.md), [start-antigravity-orchestrator](../.agents/skills/start-antigravity-orchestrator/SKILL.md)
- Claude Code adapter: [docs/claude-orchestration.md](docs/claude-orchestration.md)
- Mission: [docs/mission.md](docs/mission.md)
- User guide: [docs/user/README.md](docs/user/README.md)
- Contributing: [CONTRIBUTING.md](CONTRIBUTING.md)
- Works with: [standards](../standards/README.md), [chores](../chores/README.md) (`next-task`, `creds`, `pr-body`, `forge`), [cost](../cost/README.md) (vendor budgets and free tiers), [forge](../forge/README.md) (write budgets and one-forge PR policy), [secrets](../secrets/README.md) (agent session credentials)
