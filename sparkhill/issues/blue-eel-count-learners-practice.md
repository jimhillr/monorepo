---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Count visitors and visits"
order: 71
added: 2026-12-30
---

Count practice on children's profiles, as totals only: how many learners practiced in the last 30 days and how many sessions ran. Today a learner's session sends nothing and isn't counted ([decision 0010](../docs/decisions/0010-count-use-without-tracking.md), item 4). It needs a new version of the [learner notice](../docs/privacy/learner-notice.toml) that says so first, which asks every guardian to agree again, so do it together with the next change to that notice that families must read anyway. Then count sessions in the API Worker from what a session's start already tells it, with no new request from the tablet, and show the totals on **Usage**. A learner whose guardian hasn't agreed to the new version isn't counted. About 1 session, $0.
