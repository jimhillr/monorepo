---
kind: todo
priority: priority
tags: [agent-generated]
epic: Provable picks
order: 20
added: 2026-12-27
---

Point 7 of [decision 0027](../docs/decisions/0027-a-pick-is-proven-from-stated-axioms.md), and sections 3 to 5 of [the proof](../docs/user/how-we-pick-proof.md). In `bear_down/clinch`, prove a side for a game whose answer is "it depends": the worth of the seeds as polynomials in the home rate with exact fractions, the seven columns of theorem 4, the tree of theorem 3, a third branch for ties (at most 1 in 100), and the running margins for strength of victory and of schedule together (merging on victory alone is wrong, section 5). Reuse exact-4's seeds and finishes. Win chances and the home range come from `bear_down_clinch::curve`; a curve file that isn't for the season being played (`Yearly::is_for`) proves nothing, and the build says so. Each answer has a certificate that a separate, small checker adds up again, rounding against the pick, with Kani proofs of one step of the sum. "Not proven" and "ran out of time" stay apart. Output, added to the guide file and changing nothing that is there: the side, whether it is right in every finish or proven from the curve, and the swing on the curve for the order. Named tests on 2026 before week 16's Sunday: Bears, right in every finish for the Chiefs over the 49ers and for the Saints, Jaguars, Panthers, Titans and Dolphins, and Giants over Lions from the curve; Vikings, Giants over Lions from the curve with a swing of 0.01 points; for the Bears nothing on Browns at Ravens, Patriots at Jets and Buccaneers at Falcons. The page doesn't change yet. A throwaway program did this in the design (point "How it was checked"); it left ties out, so numbers may move a little. Say so in the pull request if a named test does.
