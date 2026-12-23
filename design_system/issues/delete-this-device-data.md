---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-serve deletion (risk 0004)"
order: 60
added: 2026-12-23
---

Add **Delete this site's data on this device** to the **Privacy choices** panel ([consent component](consent-component.md); [risk decision 0004](../../risk/docs/decisions/0004-self-serve-data-deletion.md), PRIV-204): one button and one confirm that clears every key the app's `docs/privacy.toml` lists (local storage, session storage, cookies it set) and reloads. Test it against Bear Down's `privacy.toml`.
