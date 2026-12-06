---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Private GitHub / Phase 4: our own runner"
order: 40
added: 2026-12-06
---

Run the trusted mise run //:pr-ci once per ready change on a runner we control and post jimhillr/checks to both forges ([plan](../docs/plans/2026-12-private-github.md)); this closes [forge-independent CI](../docs/issues/forge-independent-ci.md). First ask Jim, with costs, which seat: a FluxCloud box with a GitHub self-hosted runner and GitLab Runner (about $15 to $30 a month, fixed; needs the fluxcloud-account human task), Cloudflare Containers (about $40 to $60 metered, Workers Paid), or stay on forge minutes and keep GitHub public. Keep a break-glass workflow on each forge running the same command. Done when one change is checked once on our runner with its status on both forges.
