---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Cheapest way to watch / Phase 5: Flex risk"
order: 51
added: 2026-12-21
---

Finish [data/flex/history.csv](../data/flex/history.csv) so the flex estimate can go live. The model, its held-out Brier eval, the expected flex cost, the robust plan and the page's flex warnings all landed with phase 5, but the guide shows none of it until [data/flex/seasons.toml](../data/flex/seasons.toml) marks at least three seasons complete. The history was started on 2026-12-21 from news reports found by search, because the session's network couldn't open a full season list (Wikipedia's "List of Sunday Night Football results", NFL.com); rows are likely missing (an NBC Sports piece counts five 2024 flexes through week 15, and the file has four for that season). Needs those hosts allowed for agent sessions (Jim). Then: check each season from 2016 (Sunday night flexes from week 5) to 2025 against a full list, add the missing rows with a source, include Monday and Thursday flexes since 2023, mark each checked season in `complete`, backfill 2006 to 2015 if the list has them, and rerun `flex_model_beats_the_base_rate_on_held_out_seasons`. When the estimate first shows, check the page on a phone and add a sentence on flexes to the user guide's "How to find the cheapest way to watch". Flexes out of Sunday night (a team's own night game moving to the afternoon) aren't modeled; decide then whether they need to be.

Jim (2026-12-22): allow `en.wikipedia.org` for agent sessions (he adds it in the cloud environment's network settings) and use its season lists, with attribution under CC BY-SA. NFL.com stays out: its terms allow only individual non-commercial use.
