---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Jim asked on 2026-12-08 for a to-do to "grill me on its purpose and design". Gumby is only a placeholder: its [mission](../docs/mission.md) is a first guess from one message ("a climbing app for people who are learning to climb ... kinda like strava for climbers") and his old profile line "Data-driven health and fitness for everyone". The old site, 6umby.com, is gone, and the cloud sandbox could not reach the Wayback Machine (archive.org is blocked by its network policy), so nothing of its design was recovered.

Interview Jim, one question at a time, and record his answers (quoted, with the date) in `docs/mission.md` and `docs/roadmap.md` in a `needs-human` PR. Cover at least:

- **The old site.** What did 6umby.com do and look like? Ask for screenshots, notes, an old repo, or a Wayback Machine snapshot he can open himself, and summarize them in the mission without copying anyone else's assets.
- **Who it is for.** Gym or outdoor, bouldering, ropes or both, and how new "learning to climb" means. Why "data-driven health and fitness" became climbing.
- **The core loop.** What a climber logs (routes, grades, attempts, sends, time, heart rate, photos), and how fast it must be at the wall. Which device: phone web app, watch, both.
- **Progress and social.** Which numbers show improvement; whether friends, follows, kudos, clubs or gyms are in, and how to keep beginners from feeling judged.
- **Data and privacy.** Where sessions and any location live, who sees them, export and delete ([user trust](../../standards/docs/user-trust.md)); whether it should build on [luggage](../../luggage/README.md).
- **Design.** The look and feel, and whether the old green Gumby logo (`me/assets/images/gumby.svg`) stays the brand.
- **The name.** "Gumby" is a famous toy trademark and climbing slang for a beginner ([name check](../docs/names/gumby.md)): keep it and clear it before promotion, use "6umby", or rename. Until he decides, `docs/public.toml` keeps Gumby off the public site.
- **Priority.** Where Gumby sits against Bear Down, Blue Eel and the other products, and whether it stays on hold after the interview.

Then file the first build issues, and write `docs/requirements.md` with Jim's approval.
