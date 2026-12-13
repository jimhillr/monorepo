---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Prediction model
order: 55
added: 2026-12-13
---

The live guides ask the second opinions of [decision 0016](../docs/decisions/0016-second-opinions-on-each-pick.md), but the archive's past weeks skip them (`guides::Opinions::Skip` in `cli/src/main.rs`), because they add about 55% to each week's simulation and the archive is already the slowest part of the data build (about 5 min 48 s on 4 cores). So a past week shows every pick as firm, even one the live guide called a lean. Once step 2 of [fast-guide-refresh](fast-guide-refresh.md) rebuilds only the week a new final completes and keeps the rest from the live site, switch the archive to `Opinions::Ask`, update the note on `second_opinion_simulations` and `firm` in [rooting-json.md](../docs/rooting-json.md) and the decision's archive line, and check the archive test in `cli/src/main.rs` still passes.
