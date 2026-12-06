---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Tracing accuracy
order: 50
added: 2026-12-05
---

Build the `curves` check ([the tracing accuracy plan](../docs/plans/2026-12-tracing-accuracy.md), design section 2), after [letters-as-curve-files](letters-as-curve-files.md) (the reasons and the `TracingCheck` interface it plugs into are in `webapp/src/tracing_check/`). Steps: drop stray taps; resample each stroke evenly along its length; pair strokes in the order drawn; line the tracing up with the letter (each letter of a word moved by the centre of its ink, one scale for the whole tracing) and keep the move and scale as measures; per stroke, the Fréchet distance and the average distance under dynamic time warping; then the size band and the up-and-down tolerance, with sideways free. Every tolerance is a named constant in one place, starting from the prototype's (48 points a stroke, leash 18 units, average 6, size 75% to 125%, 20 units up or down). It is not wired to the app yet: this PR adds it to the scorecard beside `points` and adds tests for each row of the plan's table, including that no letter passes as another and that c and C, o and O, a and q stay apart. It also answers [blue-eel-tracing-check-scales](blue-eel-tracing-check-scales.md): add the timing test for a five-letter word there.
