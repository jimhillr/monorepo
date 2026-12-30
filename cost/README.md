# cost

[![Eval coverage](https://raw.githubusercontent.com/jimhillr/monorepo/evals-results/badges/cost.svg)](https://github.com/jimhillr/monorepo/blob/evals-results/verdicts.json)

The cost check: it holds each project's cost analysis
(`<project>/docs/cost.toml`) to the budgets in the tech radar and the free
limits in `standards/radar/limits.toml`, so a PR that could change what the
repo costs is caught before it merges. The format and rules are in
[docs/cost.md](docs/cost.md); the design and phases
are in the [cost check plan](docs/plans/2026-11-cost-check.md).

## Crates

| Crate | Job |
| --- | --- |
| `model` (`cost_model`) | Serde types for `docs/cost.toml`, `limits.toml`, `detectors.toml` and the radar's vendor blips; the rules (COST-001 to COST-010), each product API's `docs/api.toml` and its rules (API-001 to API-009 and API-012, [api.md](docs/api.md)), the detectors, the PR summary, the renewals list, the financial ledger and runway ([money.md](docs/money.md)) and each product's runway bar health ([health.md](docs/health.md)) as pure functions. No I/O, so pane and the eval engine can use the same rules and money maths. |
| `cli` (`cost_cli`) | The `cost` binary. It reads files through git (tracked files only), and at a commit through one `git cat-file --batch`. |

## Commands

```bash
# Check every project's docs/cost.toml. Warnings, exit 0.
cargo run -p cost_cli -- check
# Check every product API's docs/api.toml: one access category per
# endpoint, site-only, monetized or flags (API-001 to API-009, API-012). Exit 1 on any.
cargo run -p cost_cli -- api-check
# Only report per-project findings for some projects; account-wide totals
# (COST-005, COST-006) still read every project.
cargo run -p cost_cli -- check --projects cookbook,pane
# Exit 1 on any finding except COST-008 to COST-010 (phase 3).
cargo run -p cost_cli -- check --strict
# Also append a result for each `cost` eval in the checked projects'
# evals.toml (stage ci) to the eval engine's results file.
cargo run -p cost_cli -- check --projects cookbook --evals-results target/evals-reports/evals-results.jsonl

# The [[cost]] entries that renew in the next 60 days (or already passed
# their `renews` date), soonest first; the human issues digest lists them.
cargo run -p cost_cli -- renewals --within 60

# The PR cost summary against a base branch, as Markdown; --json also
# writes the labels (`cost`, `needs-human`) and reasons for PR CI.
cargo run -p cost_cli -- summary --base origin/main --json cost.json

# The financial ledger: this month's statement and the runway, into
# target/money/ (needs full git history). See standards/docs/money.md.
cargo run -p cost_cli -- money
cargo run -p cost_cli -- money --month 2026-11 --out standards/money

# Each product's health.json for the runway bar, from the runway, the
# usage and billing files and standards/money/health.toml. See docs/health.md.
cargo run -p cost_cli -- health --usage free-tier-usage.json --billing billing-check.jsonl

# Rewrite the limit tables in standards/docs/free-tiers.md from limits.toml,
# or (--check) fail when they are out of date.
cargo run -p cost_cli -- render
cargo run -p cost_cli -- render --check
```

The audit runs it through `standards/scripts/cost-check.sh`. It reads only
files in the repo, needs no credentials or network, and takes well under a
second once built.
