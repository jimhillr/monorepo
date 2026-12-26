---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-26
---

Send the latest score with the page itself to a browser that already holds a site pass, so a returning fan sees it at first paint instead of after the app starts (about 4 seconds on a weak phone, measured 2026-12-25). Only with a valid pass: a page that gave the score to anyone would be an open feed, which [cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md) and BALLDONTLIE's terms rule out, so a first visit still waits for the check. It takes three things. (1) The pass in an `HttpOnly`, `Secure`, `SameSite=Lax` cookie, since a page load sends no `localStorage`; Bear Down sets no cookie today, so the privacy manifest and guide change with it. (2) Code in front of the static page, such as a Pages Function, that checks the pass and writes the scores in, with `Cache-Control: private`, inside the limits per client. (3) The app takes those scores over with nothing moving (WEB-201). Compare first with a smaller step: a few lines of script that read the score with the kept pass while the app downloads. Done when a returning visit on the throttled page shows the score within a second of first paint, and a visit with no pass carries no score.
