---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

homer shows one `Price` and scores `--max-price` against it, but `parse_property_details` in `src/zillow.rs` takes Zillow's `price` field or falls back to `zestimate` without reading `homeStatus`. Per Zillow's property schema, `price` is the asking price for a `FOR_SALE` home, the last sale price for a `SOLD` or off-market one, and the monthly rent for `FOR_RENT`, so a $2,500/month rental would "meet" `--max-price 800000` and an estimate looks like an asking price. HOME-001 already says the Zestimate stands in only when there is no list price. First record one documented sample response for each status (see [contract-fixture-from-documented-response](contract-fixture-from-documented-response.md)), then read `homeStatus`, label the line (`Price: $750,000 (for sale)`, `(Zestimate)`, `(sold 2019)`, `(rent per month)`), add `price_kind` to the JSON, and count a rent price as unknown for `--max-price`. Update HOME-001's accept line and add an eval per status. Found by the homer actor: [report](../docs/audits/2026-11-29-homer-requirements-reality.md).
