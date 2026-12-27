---
kind: todo
priority: priority
tags: [agent-generated]
epic: Provable picks
order: 40
blocked_by: [bear_down/issues/provable-3-test-on-25-seasons.md]
added: 2026-12-27
---

Point 8 of [decision 0027](../docs/decisions/0027-a-pick-is-proven-from-stated-axioms.md). Picks shows the proven sides as one list with one plain reason each: "Root for" in order of swing, then "Only for a tiebreaker", then "Could go either way" with no side, then one line with how many games can't change the team's seed. No percentage, limit or "lean" on the page. In the weeks before the proofs start, the picks stay estimates and the page says so in words. The reason names what the pick moves, from `clinch.moves`. Retire the order of 0025's point 4 and `decided_by` with its three words, the note on a split game, and their tests. BEAR-001, BEAR-004, BEAR-005 and BEAR-024 in [requirements.md](../docs/requirements.md) change with their evals: a game that counts toward a magic number may have no side. They need Jim. Update the [guide](../docs/user/rooting-guide.md) and [rooting-json.md](../docs/rooting-json.md). Pictures at phone and desktop sizes; the agreed look is a list with the team in bold, the time on the right and the reason below.
