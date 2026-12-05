---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-28
---

Replace every generic "platform" with the plane it means (dev plane or shared plane, `standards/docs/planes.md`) (Jim, 2026-11-28: "We are either working on software-dev-platform or technical-platform. There should be no generic reference to either or both."; glossary entry **Platform** in `standards/docs/glossary.md`).

About 40 places say "platform work", "the platform", "platform services" or similar without a tier, including AGENTS.md ("Products are separate companies", "Product share", outside Jim's quotes), decisions 0013, 0018 and 0019, `.agents/skills/start-a-new-task/SKILL.md`, `chores/src/tiers.rs` and `chores/src/main.rs` (the product share help text), and several project READMEs. Find them with `git grep -n -iwE 'platform'` and skip `software-development-platform`, `technical-platform` and quotes of Jim.

Done when every remaining "platform" outside Jim's quotes is a plane name. Do it with or after issues/planes-rename.md.
