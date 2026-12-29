---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-28
---

Blue Eel's card on Jim's site promises "Nothing a learner draws leaves the device." (`tagline` in [public.toml](../docs/public.toml), shown at me.jimhillr.com). That holds for the public while `LEARNER_SHARING` is "off", but the app already lets a guardian share drawings for any people whose `learner_sharing` flag is on, and the promise becomes false for everyone the day sharing opens. SPRK-006 in [requirements.md](../docs/requirements.md) was reworded for this on 2026-12-27; the card wasn't. Reword it now so it is true either way and at most 110 characters, for example "Practice writing letters and words by tracing them. No account needed to practice.", and check the home page's "Nothing leaves this device." ([home.rs](../blue_eel/src/pages/home.rs)) against SPRK-006 in the same pull request. Must land before the pull request that turns `LEARNER_SHARING` on ([order of work](README.md)). Found by the anonymous visitor audit of me.jimhillr.com, 2026-12-28.
