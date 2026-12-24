---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Version 4 art pipeline / Phase 2: first book"
order: 80
added: 2026-12-22
---

Build the cast sheets, then Go Climbing both ways, Whole and Pieces ([decision 0002](../docs/decisions/0002-v4-ai-art-pipeline.md) point 2), with Jim running the batches in Flow ([his steps](../docs/runbooks/first-flow-session.md); the cast batch is made and waits for him). The front and back covers go through the same batches as the spreads: the book needs both to pass the check. Put the two contact sheets to Jim (`needs-human`); his pick sets the default recipe and the scaffold detail for the other books. Record how many uploads and minutes the book took and whether Flow's AI Pro allowance held, in the decision's Cost at scale. Set `max_clean_change` in [v4/pipeline.toml](../v4/pipeline.toml) from the first real clean batch: what the clean tries the review passed measured, with a little room (Jim's pilot "light cleanup" measured 40%), and correct the other `[check]` limits there if they fail good pictures ([cli README](../cli/README.md#check)). Build each with [`psy-ents art book`](../cli/README.md#book) and look at the hidden things: a clean pass sees the eggs already on a stitched spread, so where the model moved one, the vector egg on top could show double.
