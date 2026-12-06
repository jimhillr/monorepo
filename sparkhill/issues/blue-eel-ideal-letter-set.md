---
kind: todo
priority: priority
tags: [agent-generated]
epic: Tracing accuracy
order: 95
added: 2026-12-06
---

Jim, 2026-12-06: "the letter curves we made are really accurate to the human made traces. I'd like to make a second set that follows the start and end points of the existing but makes all the straight lines straight and curves perfect circles where normal for English lettering. We preserved a lot of the human error where I'd like to preserve only the general stroke directions." Add an idealized letter set beside `tracing/letters/` (the traced set stays): each stroke keeps its start point, end point and direction, straight parts become exact lines and round parts exact circular arcs (an o, the bowls of a, b, d, g, p, q, the arches of n, m, h, r, u), other curves (s, the tail of j, g, y) smooth Beziers fitted through the same points. Generate it with a tracing-crate tool from the traced SVGs plus a short hand list of which segments are lines or arcs, so a regenerated set never drifts; add a second contact sheet, run the tracing scorecard on both sets, and let the experts choose the set per learner (a `letters` mode: `traced` or `ideal`) that drives the demonstration, the curves check and the font. Each set carries its lettering version ([blue-eel-lettering-versions](blue-eel-lettering-versions.md)).
