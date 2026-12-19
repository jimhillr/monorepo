---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Row 15 of the [vendor register](../reliability/docs/vendors.md#15-housing-data-for-homer) says homer's fallback when RapidAPI is gone is to "keep what was fetched as committed files, so homer keeps working on old data". homer's accepted [decision 0001](../homer/docs/decisions/0001-web-ui-data-source.md) says the opposite ("No Zillow data is stored on a server or in the repo beyond test fixtures"), as do Zillow's terms it cites, and no code saves a lookup anyway. Change the fallback to the one decision 0001 already keeps: manual entry, where the person types the house's facts and homer still scores them. The reliability domain has no `issues/` folder, so this sits at the root. Found by the homer actor's cost-drift audit: [report](../homer/docs/audits/2026-12-05-homer-cost-drift.md).
