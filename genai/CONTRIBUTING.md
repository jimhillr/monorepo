# Contributing to genai

## Getting Started

### Install Toolchain

`genai` is a docs-only project today: it needs no toolchain beyond `mise` itself (see **Dev commands** in the root [AGENTS.md](../AGENTS.md)):

```bash
cd genai
mise install
```

### Build

There is nothing to build yet. The domain's rules and adapters are Markdown documents, alongside shared skills in [`.agents/skills/`](../.agents/skills/).

### Test

To run the project's CI task, as PR CI runs it:

```bash
mise run ci
```

Run `mise run //:audit` (or `bash standards/scripts/audit.sh`) from the repo root to check repo standards, including this project's `README.md`, `CONTRIBUTING.md`, `royalty.toml`, and user guide (`DOC-001`..`DOC-008`, `ROY-001`, `STD-004`).

If you change any skill under `.agents/skills/`, PR CI also runs the `Agent Skills` workflow ([pull-request-agent-skills.yml](../.github/workflows/pull-request-agent-skills.yml)) to validate Agent Skills frontmatter and the `.claude/skills` symlink.

## Changing the docs

- Keep vendor-agnostic rules in [AGENTS.md](AGENTS.md) and [docs/orchestration.md](docs/orchestration.md); put vendor-specific mechanics in their own adapter doc (such as [docs/antigravity-orchestration.md](docs/antigravity-orchestration.md)).
- Follow the [glossary](../standards/docs/glossary.md): name the plane (`dev plane`, `shared plane`, `product plane`) rather than saying "platform", and use "risk" only for risk to end users.
- Update [docs/user/README.md](docs/user/README.md) in the same PR when a change alters how operators or agents start or run orchestration.
