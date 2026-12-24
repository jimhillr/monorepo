---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Each product stands on its own"
order: 90
added: 2026-12-24
---

Drill moving Blue Eel to a new address ([standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md), "What the move takes after this"). After the [identity file](../../standards/issues/product-identity-file.md) lands, serve Blue Eel on a spare host by changing only `docs/product.toml` and one infra apply, and write down every other thing that had to change; each is a bug in the identity file work. Build the hand-over page the old host serves: it carries a guest learner's practice from the old origin to the new one (a browser keeps it per origin, so a plain redirect loses it), then redirects. Put the steps in `docs/isolation.md` under a new `## Moving to a new address`. Remove the spare host after.
