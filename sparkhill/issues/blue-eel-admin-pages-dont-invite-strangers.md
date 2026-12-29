---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Don't offer an account on pages an account won't open. Signed out, /flags, /support-inbox, /feedback-inbox and /personas say they are for Blue Eel's admin and then "No account yet? The same button makes one, free.", and the experts' pages (such as /tracings, /questions and /lettering) say the same though experts are appointed. Someone who follows it makes an account and is still refused. Drop that line on the admin's pages, and on the experts' pages say "Experts are appointed" with a link to [Ask to join](../docs/decisions/0008-journeys-by-actor.md). The words are in [sign_in_here.rs](../blue_eel/src/components/sign_in_here.rs) and [experts/views.rs](../blue_eel/src/experts/views.rs). Found by the [2026-12-24 visit as a newcomer](../docs/audits/2026-12-24-anonymous_visitor-anonymous-visit.md).
