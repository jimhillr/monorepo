---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Paint every version 5 page in two passes, so the hidden things and arrows belong to the scene. Jim, 2026-12-24: "the easter eggs appear to be just added after the fact. We should have them fit in better to the scene. Maybe there is a two phase flow approach for v5. Where we do the initial flow, then add all of our final touches, then do a final flow where it is asked to change very little but to focus on the overlays and integrating them."

- **Pass 1** is today's whole flow. Then the pipeline sets the hidden things, arrows and pretend-power marks on the passed page. The verse, badge and title stay off: the model never paints words, so they still go on last as type.
- **Pass 2** sends those pages back in one upload and one prompt: change almost nothing, and paint the added things into the scene (same washes, outlines, light and shadow, sitting on the ground or tucked behind something). The [clean flow](../cli/README.md#check) is most of this already: it needs the one-prompt batch, the overlays set on first, and its own prompt.
- **Check it:** every hidden thing is still there and still hidden (the egg check exists for stitched spreads), every arrow points the same way, and nothing else moved. This gives `max_clean_change` in [v4/pipeline.toml](../v4/pipeline.toml) its first real measurements: set it to what the passed tries measured, with a little room (Jim's pilot "light cleanup" measured 40%).
- **The book step** must then leave those layers off, or each one shows twice.
- Try it on one or two pages before a whole book. Goes with [painted arrows](v5-painted-arrows.md).
