# genai

A dev-plane domain (`plane = "dev"`, `kind = "tooling"`) that owns multi-vendor AI coding agent orchestration, thread count and concurrency rules, usage ceilings, vendor adapters and skills for `jimhillr/monorepo`.

**Why it is named `genai`:** work in this repository is carried out by multiple generative AI coding agent vendors (Anthropic's Claude Code, Google's Gemini/Antigravity, and future vendors). Naming the domain `genai` instead of a single vendor keeps orchestration policies, budgets and skills vendor-neutral while letting each vendor plug in a small adapter.

- Agent rules (all vendors): [AGENTS.md](AGENTS.md)
- Common thread creation protocol & vendor adapter matrix: [docs/orchestration.md](docs/orchestration.md)
- Gemini/Antigravity orchestration adapter: [docs/antigravity-orchestration.md](docs/antigravity-orchestration.md)
- Antigravity startup skill: [start-antigravity-orchestrator](../.agents/skills/start-antigravity-orchestrator/SKILL.md)
- Mission: [docs/mission.md](docs/mission.md)
- User guide: [docs/user/README.md](docs/user/README.md)
- Contributing: [CONTRIBUTING.md](CONTRIBUTING.md)
- Works with: [standards](../standards/README.md) (repo-wide rules and [decision 0013](../standards/docs/decisions/0013-credit-window-scheduler.md)), [chores](../chores/README.md) (`next-task`, `creds`, `pr-body`, `forge`), [cost](../cost/README.md) (vendor budgets and free tiers), [forge](../forge/README.md) (write budgets and one-forge PR policy), [secrets](../secrets/README.md) (agent session credentials)
