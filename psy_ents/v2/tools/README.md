# Version 2 tools

Small Node scripts that build the version 2 plan and manuscripts and check
them. Like the version 1 drawing scripts, they are a marked exception to the
Rust-only rule, which Jim allowed on 2026-12-22. The to-do
[port-drawing-tool-to-rust](../../issues/port-drawing-tool-to-rust.md)
covers replacing them.

- `plan/plan.js` with `plan/patch16.js`: the books, their disciplines, words
  and story outlines. `node plan.js <file>` writes
  [the plan](../../docs/plans/2026-12-series-v2-plan.md) and checks the
  "5 words from one discipline, 1 each from 5 others" rule.
- `manuscripts/a.txt` to `d.txt`: the verses, picture notes and hidden
  things, four books to a file.
- `manuscripts/mk.js`: `node mk.js <folder>` writes
  [the manuscripts](../manuscripts/README.md) and checks each book against
  the plan: twelve spreads, the ten planned words in the planned order, and
  each word marked in its verse. Its syllable count is rough and over-counts
  words such as "reached", so its warnings are a prompt to read the line
  aloud, not a failure.
- `draw/`: the scripts that drew the version 2 pictures and built the
  books. See [draw/README.md](draw/README.md).
