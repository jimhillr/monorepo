---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Operate 0005 / Phase 3: pages"
order: 20
added: 2026-12-26
---

Send low pages to Jim's phone and give him a place to deal with them ([operate decision 0005](../decisions/0005-three-alarm-levels.md), items 6 to 14 and 16). Needs [the watchdog](operate-phase-1-watchdog-worker.md).

1. The rules in plain Rust with the clock passed in: two looks to open (three with no answer) and two to end, working hours by zone name, one page for each product, repeats, Acknowledge, and a problem that returns within an hour. Test both daylight saving changes, a Friday 16:59 and 17:01, and a problem that opens and ends overnight.
2. The `send(page)` port with Web Push as its first seat, high urgency and a short lifetime, so an old page doesn't arrive a day late. The signing key is minted by Infra Mint for this workload alone. Add its row to [the vendor register](../../../reliability/docs/vendors.md), the radar and the cryptography inventory (P-256, fixed by the Web Push standard).
3. In pane: installable as an app, a **Connect this phone** button, and a **Problems** list with the product's words, what to do, Acknowledge and the link to the product's admin page. Pane sits behind Cloudflare Access, so check that the app manifest and the service worker load through it, and that a tap after the Access session has ended signs in and lands on the problem.
4. The Monday 9:00 test page, and pane lights for the watchdog's last look and for whether a phone is connected. A phone the carrier says is gone turns the light red.
5. One page in the user guide: connecting a phone and letting it through Do Not Disturb.

Prove it with a made-up problem in a sandbox and one real test page. Ask Jim for the one thing only he can do, pressing Connect on his phone. Measure how long the page took to arrive and write it in the decision.
