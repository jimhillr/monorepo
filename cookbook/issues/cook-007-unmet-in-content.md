---
kind: fix
priority: priority
tags: [agent-generated]
epic: Content curation
order: 15
added: 2026-11-29
---

COOK-007 ("the recipes are real and varied") is not met, but its verdict says `unknown` because its only eval is a `judge` that has never run. In `content/`, 120 of the 365 recipes share a title with another (41 titles repeat; "Crispy zucchini Bites" is used 15 times), titles contradict their own text ("Crispy zucchini Bites" is "a delicious thai dish combining chicken with fresh zucchini served with noodles"), and steps are templated ("Prepare fish by cutting into bite-sized pieces" opens 57 recipes). Add a `cargo` eval for the measurable half of the requirement (no two days share a title) as a ratchet whose baseline of duplicate titles may only go down, so the verdict shows the real state and each curated recipe moves it; reword COOK-007's Accept if a ratchet is how it is met until the content epic ends. See the [requirements-reality audit](../docs/audits/2026-11-29-cookbook-requirements-reality.md).
