---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Management app / Phase 4: saving as content PRs"
order: 40
added: 2026-11-28
---

Let the management app's Worker ([its server check](../manage_worker/README.md)) save a curator's change as a content change request that touches only `cookbook/content/`, one open request at a time that later saves add to, sent **through the forge gate** (`jimhillr/gate`, forge decision 0001), so it works on whichever git host is primary (Jim, 2026-11-28, on a decision card: "Through the forge gate", chosen over GitLab content MRs with a project token and over waiting for a GitHub App). The management app's Worker holds no git host token: it calls the gate, which checks the caller and that every file is under `cookbook/content/`, opens or updates the request, and merges it on Jim's approval like any other. Validate every file with `data_md` before sending, and fix [data-md-writer-keeps-other-sections](data-md-writer-keeps-other-sections.md) first. The gate is live, but it has no way to take a change from another Worker yet, so that comes first (a forge change); until then the management app is read-only. See the [roadmap](../docs/roadmap.md). Each save is a typed change with a JSON Schema (`schemars`), the shape of a luggage cube, so luggage can take saves over later (Jim, 2026-11-28: "Cube-shaped saves, luggage later", roadmap decision 3).
