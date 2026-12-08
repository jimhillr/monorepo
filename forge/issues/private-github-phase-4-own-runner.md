---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Private GitHub / Phase 4: runner seats behind one port"
order: 40
added: 2026-12-06
---

Put the trusted `mise run //:pr-ci` behind one runner port with three seats and a switch in pane ([plan](../docs/plans/2026-12-private-github.md), [decision 0009](../docs/decisions/0009-private-github.md) point 7). Jim, 2026-12-06: "implement the cloudflare containers option as our second vendor, but not turn it on. We will use GitHub until we have cash flow to support containers." Active seat: forge-hosted runners (GitHub Actions for PRs, GitLab CI for MRs), unchanged. Second seat: Cloudflare Containers, built and off ([its own issue](private-github-containers-seat.md)). Third seat: a self-hosted box on Flux running the GitHub and GitLab runners, designed in the vendor register and off. Add the seat to [the vendor register](../../reliability/docs/vendors.md). Done when pane shows the CI seat switch (forge-hosted on), flipping it in a dry run routes a change to the chosen seat, and the result is one `jimhillr/checks` status on both forges ([forge-independent CI](../docs/issues/forge-independent-ci.md)).
