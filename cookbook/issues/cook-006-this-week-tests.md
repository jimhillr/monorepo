---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

COOK-006 says the home page links to this week's plan and the sidebar lists this week's recipes and nearby plans, but no test checks "this week". `home-navigation.spec.ts`'s plans selector accepts any `.plan-card a` (and `a[href="/plan/1"]`), and `sidebar.spec.ts` is untagged and only counts 1 to 7 recipe links and 4 plan links. Add tests tagged `@req:COOK-006` with a fixed clock (as `today-link.spec.ts` does): on Saturday 28 November 2026 the home card, header and sidebar Plans links open /plan/48, the sidebar's daily links are Mon 23-Nov to Sun 29-Nov, and its plans are weeks 48 to 51. See the [requirements-reality audit](../docs/audits/2026-11-29-cookbook-requirements-reality.md).
