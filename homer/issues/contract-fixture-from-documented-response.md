---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Every homer eval runs against hand-written mock bodies (`tests/cli.rs`, `src/zillow.rs` tests), so the field names homer reads (`price`, `zestimate`, `bedrooms`, `livingArea`, `hdpUrl`, the `address` object) are only checked against what the code already assumes: if the zillow-com1 `/property` response changed shape, every eval would stay green while every lookup came back empty. Add fixtures in `tests/fixtures/` copied from the API's own documented example responses on its RapidAPI page (named and linked as the source, no live Zillow data and no key use), with a test that parses each and checks the fields homer reports, and one eval that names it under HOME-001. Add a `human-check` setting for Jim to compare one real lookup with the fixture after the API page changes. Found by the homer actor: [report](../docs/audits/2026-11-29-homer-requirements-reality.md).
