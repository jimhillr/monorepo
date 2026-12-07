---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 1: Stripe and the pay libraries"
order: 20
added: 2026-12-06
---

Create the shared-plane `pay` project ([plan](../docs/plans/2026-12-sponsorship-portal.md#shape-a-shared-plane-library-and-one-shared-deployment)): `pay_core` (the `Seat` port, `Money` in integer cents, `Attribution { app, placement }` with `Placement` as a closed enum, `Receipt`, a fake seat) and `pay_stripe` (a thin client over the Worker fetch for creating a Checkout Session with metadata and listing settled charges, refunds and fees; no SDK, no JavaScript; tests on recorded fixtures). Both build for wasm32-unknown-unknown. Ship the project with docs/project.toml (plane shared, kind library), cost.toml, threat.toml, a user guide for developers, and mise tasks. $0, about one session.
