---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-20
---

Jim started Gypsy on 2026-12-20: "The project is an adventure map. Similar to Cued we want to be able to put places to visit and fun things to do on a map and then add metadata to each about when we visited, attach a link to a photo album and also who went etc..." The [mission](../docs/mission.md) is a first guess from that one message.

Interview Jim, one question at a time, and record his answers (quoted, with the date) in `docs/mission.md` and `docs/roadmap.md` in a `needs-human` PR. Cover at least:

- **Build or use.** Would an existing app do the job ([prior art](../docs/prior-art.md))? What does it miss?
- **Who.** One family map, or many maps with different people on each? Do the people in "who went" need accounts, or are they just names?
- **Places.** Anywhere in the world, or near home first? Places only, or trips that group several?
- **Visits.** Date only, or times too? Anything else per visit (rating, cost, weather)?
- **Photos.** Which album service (Google Photos, iCloud, other)? Link only, or show a cover photo?
- **Cued.** Share code and sign-in with Cued, or keep them separate?
- **Map and table.** Jim wants the map as the main screen and a table to add and organize places ([interface](../docs/mission.md#interface)). Which columns, filters and bulk edits does the table need? Does the table work on a phone, or is it a desktop view?
- **Device and look.** Phone web app first? The jimhillr design system?
- **Priority.** Where it sits against Bear Down, Blue Eel and the other products.
- **Name.** Confirm Gypsy is for private family use only until the [name check](../docs/names/gypsy.md) conflicts are looked at again.

Then write `docs/requirements.md` with Jim's approval and file the first build issues.
