# Phase 0: Diffinery vs Forgejo-on-Flux head to head

- Epic: forge
- Phase: 0
- Priority: high

Run both candidates in sandboxes, with no production secrets:
- Forgejo, a runner and cloudflared on FluxCloud;
- Diffinery on a sandbox Cloudflare account.

Run the same tests on both:
- the conformance suite;
- a kill-the-primary drill (and for Forgejo, `PRAGMA integrity_check` on the promoted standby);
- a backup and restore;
- one week of scripted product-stream load at 150 PRs a day.

Score cases passed, data lost, upkeep hours, cost at now, 5x and 100x, and how easy it is to leave. Write the result into decision 0002 and ask Jim to pick.
