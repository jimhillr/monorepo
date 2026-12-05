# forge mission

Keep jimhillr's code, reviews and processes working the same on several git hosts, so no single provider can stop work.

## Why

On 2026-11-28 at about 14:05 UTC, GitHub suspended the jimhillr-agt machine account after about 450 PRs in 62 hours. Every safety process (CI, rulesets, reviews, scanning, Dependabot, environments) depended on GitHub, so all work stopped. Jim asked for a dev-platform domain that owns source control end to end.

## What success looks like

- Any of three hosts can be the primary. Each passes the same conformance suite.
- Each host owns one stream of work, and takes over another stream only as failover.
- Agents stay well within every host's terms, through budgets the gate enforces.
- No single token, host or sync bug can destroy our history, because immutable backups are kept.
- The 10-year path ends on hardware we own: Oxide racks, run through Flux.

## Out of scope

- Product features.
- Cloudflare deploys themselves. Those belong to infra, and forge only triggers them from mirrored main.
