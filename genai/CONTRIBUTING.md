# Contributing to genai

## Getting Started

### Install Toolchain

Install the Rust toolchain with `mise` (see **Dev commands** in the root [AGENTS.md](../AGENTS.md)):

```bash
cd genai
mise install
```

### Build

```bash
mise run build
```

### Test

```bash
mise run test   # unit and integration tests for genai_model and genai_cli
mise run ci     # fmt, clippy, build, and tests, as PR CI runs them
```

From the repo root, also verify repo standards and the Rust code quality ratchet:

```bash
bash standards/scripts/audit.sh
cargo run --quiet --manifest-path chores/Cargo.toml -- quality --check --project genai
```

If you change any skill under `.agents/skills/`, PR CI also runs the `Agent Skills` workflow ([pull-request-agent-skills.yml](../.github/workflows/pull-request-agent-skills.yml)) to validate Agent Skills frontmatter and the `.claude/skills` symlink.

### Run

```bash
cargo run --quiet --manifest-path genai/Cargo.toml -p genai_cli -- agents --check
cargo run --quiet --manifest-path genai/Cargo.toml -p genai_cli -- pace --u7 0.20 --days-to-reset 5.0 --working 0
cargo run --quiet --manifest-path genai/Cargo.toml -p genai_cli -- bootstrap --offline
```

## Architecture & guidelines

- Keep pure domain logic (profile parsing/validation, six-day pacing math, task-model classification) in `model/` (`genai_model`, zero I/O) and subprocess/API/CLI glue in `cli/` (`genai_cli`, small subcommand modules).
- Keep dependencies minimal (`anyhow`, `clap`, `serde`, `serde_json`, `toml` only — never add `reqwest` or `ring`; shell out to `chores` and `curl -sS -K -` with auth headers piped on stdin).
- Follow the [glossary](../standards/docs/glossary.md): name the plane (`dev plane`, `shared plane`, `product plane`) rather than saying "platform" or "tier", and use "risk" only for end-user risk.
- Update [docs/user/README.md](docs/user/README.md) in the same PR when a change alters how operators or agents start or run orchestration.
