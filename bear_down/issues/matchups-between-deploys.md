---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-28
---

Keep Matchups current without a deploy. The `/matchups` pages are written only when the site is built, so after a final they show the answers from before it until the next build. The standings and injury reports already refresh without one ([between deploys](../docs/rooting-json.md#between-deploys)): do the same here. Ask the odds Container for the pages after each final, keep them in the live Worker, and have the pages take a newer one through `/newer.js`. Add the "Not updated since" note the standings page has. Done when a final changes Matchups within the hour with no deploy.
