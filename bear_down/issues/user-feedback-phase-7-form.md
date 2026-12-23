---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "User feedback / Phase 7: QuickVote"
order: 72
added: 2026-12-23
---

Step 2 of 3: replace `DisagreeBox` (`web/src/main.rs`) with `feedback_dioxus::FeedbackForm`, once [Bear Down's own `/api/feedback`](user-feedback-phase-7-quickvote.md) is live.

- Product `bear-down`, one topic `verdict` (the form then skips "What is it about?"), and `about` = `{ item: "<team>.<tab>.<game>", shown: <verdict code>, variant: <arm> }`, such as `KC.playoffs.2026_12_PHI_DAL`, `doesnt_matter`, `a`. Keep the line that names the game and the verdict above the form.
- Keep a reason required, as today: either a `note_required` prop on the shared form, or keep Send off while the note is blank in Bear Down's wrapper.
- Post exposures to `/api/exposure` on the page's own origin, only with consent, and drop `TELEMETRY_URL`, `post` and the telemetry host from `public/_headers`' `connect-src`.
- Keep the arms (`Arm`, `?arm=`), and update `disagree.spec.ts`, `arms.spec.ts` and `consent.spec.ts`. If Blue Eel's phase 6 hasn't yet, add the FDBK-001, 002, 004 and 008 Playwright tests for the shared form here.
- Update the user guide and the privacy page: where it goes (Bear Down itself, not the shared telemetry service) and what is sent.
