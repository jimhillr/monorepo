---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2027-01-02
---

Keep what someone types before Blue Eel finishes loading. The prerendered page shows real text fields, so on a slow connection someone can type the year they were born on **Create a free account**, and the field goes empty when the app takes the page over. Seen on the live site on 2027-01-02: "1984" typed at once was "" a few seconds later. Buttons don't have this problem, because [prerender.rs](../blue_eel/src/prerender.rs) disables them until the app's own exist. Either do the same for the fields, or carry the typed text over. Check every prerendered page with a field, and add a browser test that types before the app has loaded.
