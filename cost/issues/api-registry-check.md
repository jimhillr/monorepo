---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-13
---

Phase 2 of the [product API access plan](../docs/plans/2026-12-product-api-access.md#endpoint-registry-docsapitoml) ([decision 0005](../docs/decisions/0005-product-api-access-and-endpoint-revenue.md)). Define the `docs/api.toml` format (host, site, `[[source]]` with terms, read date and `api_resale`, `[[endpoint]]` with path, access, sources, price, `pay_to` and `[[endpoint.share]]`) and add `cost api-check` to the audit with the plan's failure rules, above all: a `site-or-402` endpoint may never list a source with `api_resale = false`. Write `bear_down/docs/api.toml` with BALLDONTLIE as `api_resale = false` and the live scoreboard as `site`. Document the format in [cost.md](../docs/cost.md). $0, about 1 session.
