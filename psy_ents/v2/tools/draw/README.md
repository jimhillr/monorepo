# The version 2 drawing scripts (Node, a marked exception)

These files drew art draft 1 of the sixteen version 2 books in December
2026. Like the version 1 scripts, they are JavaScript and so an exception
to the Rust-only rule, which Jim allowed on 2026-12-22. The to-do
[port-drawing-tool-to-rust](../../../issues/port-drawing-tool-to-rust.md)
covers replacing them. Nothing in CI or the project's `mise` tasks runs
them.

## Files

| File | What it is |
| --- | --- |
| `kit4.js` | Scenery with a watercolor finish: sky, hills, trees, meadow, rock, and the paper and wash filter. It builds on the version 1 kit in `../../../v1/tools/draw/` |
| `fig4.js` | The figures: Psy-Ents drawn as small trees, people with jointed arms and legs, the otter |
| `sc.js` | Helpers shared by the books: zoom circles, picture cards, ponds, night skies, a house |
| `c01.js` to `c16.js` | One book each: a backdrop, 12 functions (one per spread), the cover and where the hidden things go |
| `build3.js` | Draws each picture, adds the hidden things, lays the words over it and writes the PDFs |

## Running them

They need Node, Google Chrome, ImageMagick, poppler and the Fredoka font:

```bash
cd psy_ents/v2/tools/draw
npm install --no-save @fontsource/fredoka
node build3.js /tmp/books 1 2 3   # books 1 to 3 into /tmp/books
```

`ONLY=art` stops after the pictures, `SPREADS=2,5` redraws only those
spreads (0 is the front cover, 13 the back cover) and `SKIPART=1` rebuilds
the PDFs from pictures that are already there. The words come from
`../../manuscripts/books.json`.

## How a picture is made

Each spread is one SVG, 1325 by 675 units. Chrome takes a screenshot of it
at twice that size, because the watercolor look comes from SVG filters
that only a browser draws. The words are then laid over the picture as
sharp text when the PDFs are built.

A round zoom with an orange ring is a real close-up. A zoom or window with
a dotted purple ring is a pretend power.
