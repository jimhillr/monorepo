---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Count visitors and visits"
order: 69
added: 2026-12-30
---

Turn on the count of signed-in adults ([decision 0010](../docs/decisions/0010-count-use-without-tracking.md), item 2) once the [learner notice](../docs/privacy/learner-notice.toml) says that the date an adult last signed in is also used "to count how many adults used Blue Eel in a month" and that version is live. Set `COUNT_ADULTS = "on"` in [`wrangler.toml`](../blue_eel_manage_worker/wrangler.toml) (a test there fails if the notice doesn't have the words), add a sentence about it under **How we count use** on the privacy page, and drop "not counted yet" from the experts' guide. A few minutes, $0.
