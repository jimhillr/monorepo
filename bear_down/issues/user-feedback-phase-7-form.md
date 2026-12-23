---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "User feedback / Phase 7: QuickVote"
order: 72
added: 2026-12-23
---

Step 2 of 3: replace `DisagreeBox` (`web/src/main.rs`) with `feedback_dioxus::FeedbackForm`, now that Bear Down's own `/api/feedback` and `/api/exposure` exist ([live/src/fans.rs](../live/src/fans.rs), 2026-12-23). First check the route is applied: `POST https://bear-down.jimhillr.com/api/feedback` with the header `x-jimhillr-synthetic: 1` and a valid body answers 202 (a 405 means Pages still answers). The old `pages.dev` address has no route, so the form must say it can't send there or link to the site.

- Product `bear-down`, one topic `verdict` (the form then skips "What is it about?"), and `about` = `{ item: "<team>.<tab>.<game>", shown: <verdict code>, variant: <arm> }`, such as `KC.playoffs.2026_12_PHI_DAL`, `doesnt_matter`, `a`. Keep the line that names the game and the verdict above the form.
- Keep a reason required, as today: either a `note_required` prop on the shared form, or keep Send off while the note is blank in Bear Down's wrapper.
- Post exposures to `/api/exposure` on the page's own origin, only with consent (`{"arm","season","week","tab","team"}`, with `team` for the Bears too), and drop `TELEMETRY_URL`, `post` and the telemetry host from `public/_headers`' `connect-src`.
- Keep the arms (`Arm`, `?arm=`), and update `disagree.spec.ts`, `arms.spec.ts` and `consent.spec.ts`. If Blue Eel's phase 6 hasn't yet, add the FDBK-001, 002, 004 and 008 Playwright tests for the shared form here.
- Update the user guide and the privacy page (`docs/privacy.toml`, whose consent fingerprint `CONSENT_HASH` may change): where it goes (Bear Down itself, not the shared telemetry service) and what is sent.
