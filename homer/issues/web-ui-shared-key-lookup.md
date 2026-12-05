---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Web UI / Phase 3: look up with the shared key"
order: 40
added: 2026-11-28
---

Let a visitor look a house up by address with Jim's one RapidAPI key, as [decision 0001](../docs/decisions/0001-web-ui-data-source.md) describes. Add a Pages Function, `/api/lookup`, on homer's own origin: it asks the [lookup cap](web-ui-lookup-cap.md) first, adds the key from a Worker secret server side, calls only `zillow-com1.p.rapidapi.com`'s property endpoint, returns only the fields `homer_core` reads, passes RapidAPI's quota headers back to the cap, and stores and logs no key, address or listing. The key never reaches the browser, git, OpenTofu state or a workflow (FT-002). In the same PR: a human task in `issues/human/` with its runbook for Jim to put the key into the Worker secret once (RapidAPI has no API to mint one), an entry in `standards/settings.toml`, a row in `standards/docs/secret-rotation.md` next to the CLI's `RAPIDAPI_KEY`, and updates to `docs/threat.toml` and `docs/cost.toml`. Every listing shows "Data from Zillow via RapidAPI" and links to Zillow; when the cap or the daily share is reached, the page says when lookups come back and offers manual entry. Add requirements and evals against a mock of the API, and update the user guide. See the [roadmap](../docs/roadmap.md).
