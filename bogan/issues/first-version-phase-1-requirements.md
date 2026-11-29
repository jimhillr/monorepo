---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Bogan first version / Phase 1: schema and listings"
order: 10
added: 2026-11-28
---

Add `bogan/docs/requirements.md` (prefix `BOGN`) and `bogan/evals.toml` from the [product brief](../docs/plans/2026-11-product-brief.md), which Jim approved on 2026-11-28: every listing names its maker and has no hidden hops, each hop shows its evidence level (declared, documented, verified), the transparency summary never hides what is only claimed, no white-label or copy-cat listings, buyers buy through the seller's own link, proof never enters the repo, and Bogan runs at $0. Product lifecycle gate G2 also wants a `must` for each main journey, and Jim's 2026-11-28 answers are requirements too, so cover as well: a buyer can browse by category and region and filter by evidence; a buyer can report a listing (white-label or copy-cat); a seller can apply to sell; every new seller and listing is curated before it is published, and a seller's first listing has its making hop at least documented; sellers are invite-only at first (a `should`); a seller consents to publishing their name and town, can ask for removal, and is told their names stay in git history; a third party named in a hop (a supplier, a farm) is named only as a business or with their consent; and listing photos carry no location metadata. Found missing by the small_products actor's [audit report](../docs/audits/2026-11-29-small_products-requirements-reality.md). Per `standards/docs/evals.md` the PR changes only those two files and is labelled `needs-human`; give each must an eval to be written in later phases.
