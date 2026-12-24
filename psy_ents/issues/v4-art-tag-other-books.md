---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Version 4 art pipeline / Phase 3: the other books"
order: 90
added: 2026-12-24
---
**Where it stands (2026-12-24):** books 2 to 20 are tagged, and the covers come out right too. The version 3 pages are unchanged. Two kinds of `check:` line are left:

- **Dark corners:** 21 spreads drift past 0.2%, and only in the corners. The kit's corner shading is part of the scene, so it falls behind a hand, some water or a psy-ent that reaches the page's corner. Either put the shading on its own layer in `saveLayers`, or leave the corners out of the drift check.
- **Named but not drawn:** six staging notes name someone the kit has no figure for. Lou (book 2, spread 6), Miss Maeve (book 3, spread 12) and May (book 5, spread 10) aren't in the picture. Pip (book 11, spread 5, and books 15 and 16, spread 8) is inside a zoom, so on `diagram`. Decide per picture whether to paint them in.

The original ask follows.

Tag books 2 to 20, covers included, for [`psy-ents art scaffold`](../cli/README.md#scaffold) the way Go Climbing is ([v3/tools](../v3/tools/README.md#layers-for-version-4)): give each person in `s02.js` to `s20.js` an `id` (the name's slug from `books.json`), and wrap what is drawn over a figure in `front(...)`. The shared helpers already tag psy-ents, diagrams, powers and hidden things. Wait for Jim's pick from [v4-art-pilot-book](v4-art-pilot-book.md), then do each book just before its batches. Done when the scaffold runs on every book with no `check:` line and the version 3 pages are unchanged.
