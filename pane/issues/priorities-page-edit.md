---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Work prioritization / Phase 4: edit priorities from pane"
order: 40
added: 2026-12-05
---

Make pane's Priorities page open the priorities PR itself (Jim chose "Pane opens the PR itself", 2026-12-12). The page already edits `genai/priorities.toml` and checks each half's cap; today Save copies a request for the chat. Add `POST /api/priorities` to the pane Worker (`pane/cloudflare`, already behind Cloudflare Access, so only Jim can call it): take the new file, check it parses and passes `pane_model::priorities` (`errors`, with halves from the deployed `/data/snapshot.json`), sign in as `jimhillr-pane-app` (RS256 JWT with WebCrypto, swapped for a 1-hour installation token; share the code `forge/reviewer/src/app.rs` and `forge/merger` already copy rather than adding a third copy), create a `pane/priorities-<time>` branch from `main`, commit the file, and open a PR out of draft labeled `needs-human` and `pane-edit`, with the PR-001 sections and the change list. The page shows the PR link, and keeps the copy button as the fallback when the route answers an error or `PANE_APP_KEY` isn't set ("not set up yet"). Key held by the pane Worker, like each forge App's key by its holder (forge decision 0005), so no new secrets route or service credential is needed; record that in the PR. Add the route's load eval (PERF rules). The App exists (`jimhillr-pane-app`, App ID 6303902, set as `PANE_APP_ID` in `pane/cloudflare/wrangler.toml`; HUM-058Y done 2026-12-19): read the ID from `PANE_APP_ID` and the key from the `PANE_APP_KEY` secret ([runbook](../../standards/docs/runbooks/make-pane-github-app.md)). See section 6 of the [work prioritization plan](../../genai/docs/plans/2026-12-work-prioritization.md).
