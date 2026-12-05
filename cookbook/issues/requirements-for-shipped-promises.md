---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The public site makes promises that no requirement holds, so no verdict shows if they break: the home page's privacy note ("What you type is never recorded, and Do Not Track turns recording off", `web/src/components/home.rs`) and PostHog loading only on the production host (`privacy-note.spec.ts`, untagged); the appearance picker that changes and saves the theme (`design-system.spec.ts`); the strict CSP (`csp.spec.ts`, untagged); and the mission's "anyone can cook from it for free" with no account. Add requirements for them (privacy and no-account as `must`), tag the existing tests `@req:`, and give the musts a `cd` eval. See the [requirements-reality audit](../docs/audits/2026-11-29-cookbook-requirements-reality.md).
