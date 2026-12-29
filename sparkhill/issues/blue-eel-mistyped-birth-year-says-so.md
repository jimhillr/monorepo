---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-28
---

Tell an adult who mistypes their birth year to check it. Typing "84" or "2084" in Set up your family answers "We couldn't confirm you're an adult, so you can't use this part of the app." That reads like a refusal, though nothing is kept and they may answer again. `answered` in [set_up_family.rs](../blue_eel/src/components/set_up_family.rs) accepts any number; let it accept only four digits from 1900 to this year, and otherwise show the line already there, "Type the year as four digits.", or for a year out of that range "Check the year." The words must stay neutral and never hint which year passes ([decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md), item 2). The Worker's check in [check.rs](../blue_eel_manage_worker/src/guardians/check.rs) stays as it is. Found by [the live UX audit](../docs/audits/2026-12-28-blueeel-live-ux.md).
