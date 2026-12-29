# risk

[![Eval coverage](https://raw.githubusercontent.com/jimhillr/monorepo/evals-results/badges/risk.svg)](https://github.com/jimhillr/monorepo/blob/evals-results/verdicts.json)

The risk domain: everything that protects **end users**, meaning their
privacy and data, their accounts and identity, security holes, CVEs and the
bug bounty ([glossary](../standards/docs/glossary.md#risk)). Its owner is
`risk-reviewer` (Jim).

| Where | What |
| --- | --- |
| [docs/decisions/](docs/decisions/README.md) | The domain's decisions, starting with the [bug bounty](docs/decisions/0001-bug-bounty-program.md) |
| [docs/roadmap.md](docs/roadmap.md) | The technical roadmap, including work other domains own for end users, such as hardening secret management |
| [docs/plans/](docs/plans/) | Plans, including the [bug bounty plan](docs/plans/2026-11-bug-bounty.md) with the draft policy and the [risk check plan](docs/plans/2026-11-threat-check.md) |
| [`model/`](model/) and [`cli/`](cli/) | The risk check: each project's risk model (`docs/threat.toml` and `docs/risks/`), held to the rules |
| [standards/docs/security.md](../standards/docs/security.md) | The repo-wide security rules, which link here |
| [SECURITY.md](../SECURITY.md) | How outsiders report a vulnerability |

## The risk check

It holds each project's risk model (`<project>/docs/threat.toml`, plus one
file per entry in `<project>/docs/risks/`) to the
security rules in [standards/docs/security.md](../standards/docs/security.md),
so a PR that could weaken security is caught before it merges. Until the
risk rename finishes, the file is still named `threat.toml` and its rules
are THR-xxx (the `risk-rename-*` issue files in [issues/](../issues/)).

| Crate | Job |
| --- | --- |
| `model` (`risk_model`) | Serde types for `docs/threat.toml`, the files in `docs/risks/` joined to it (`ModelText`), the PR security summary (`summarize`), the live check (`check_live`), the public surfaces inventory (`inventory_of`, which our job engine also runs against the live account) and the rules (THR-001 to THR-015) as pure functions. THR-004 (drift) reads the matches of the cost check's shared detectors through `cost_model`, so one engine reads each project's files for both checks. No I/O, so pane, the eval engine and the deep review can use the same rules. |
| `cli` (`risk_cli`) | The `risk` binary (`check`, `summary` for PR CI's security summary, `live` for the weekly live check, and `surfaces` for the public surfaces inventory). It reads each project's file, the setting ids in `standards/settings.toml`, the workflows in `.github/workflows/` and each surface's `headers` file, and runs the detectors in `standards/radar/detectors.toml` over each project's tracked files for THR-004. |

```bash
# Check every project's docs/threat.toml and docs/risks/. Warnings, exit 0,
# except a file that can't be read (THR-002) or an ID listed twice (THR-015),
# exit 1.
cargo run -p risk_cli -- check
# Only some projects.
cargo run -p risk_cli -- check --projects cookbook,pane
# Exit 1 on any finding except THR-009 (phase 4).
cargo run -p risk_cli -- check --strict
# The PR security summary against a base branch, and the labels to set.
cargo run -p risk_cli -- summary --base origin/main --labels labels.txt
# The public surfaces inventory (Markdown; --json, --strict).
cargo run -p risk_cli -- surfaces
```

The audit runs it through `chores threat-check`. It reads only files in the
repo, needs no credentials or network, and takes well under a second once
built.
