# Version 3 tools (Node, a marked exception)

The scripts that made version 3. Like the version 1 and 2 scripts they are
JavaScript, an exception to the Rust-only rule that Jim allowed on
2026-12-22 until
[port-drawing-tool-to-rust](../../issues/port-drawing-tool-to-rust.md) is
done. Nothing in CI or the project's `mise` tasks runs them.

| File | What it is |
| --- | --- |
| `words/words-source.js` | The word table. Running it checks the word rules and writes [words.md](../words.md) |
| `manuscripts/a.txt` to `e.txt` | The verses, picture notes and hidden things, four books to a file |
| `manuscripts/mk3.js` | Writes [the manuscripts](../manuscripts/README.md) and `books.json`, and checks them against the word table. Its syllable warnings are rough |
| `draw/kit4.js` | Scenery and the watercolor filter, on top of the version 1 kit in `../../v1/tools/draw/` |
| `draw/fig4.js` | The figures: Psy-Ents, people, the otter |
| `draw/sc.js` | Shared helpers: the magic look of a power, magnifying lenses, ponds, night skies |
| `draw/nods.js` | The small far-off callback to each book |
| `draw/s01.js` to `s20.js` | One book each: 12 spreads, the cover and where the hidden things go |
| `draw/build4.js` | Draws the pictures, adds the hidden things and the words, and writes the PDFs |

## Drawing a book

This needs Node, Google Chrome, ImageMagick and the Fredoka font:

```bash
cd psy_ents/v3/tools/draw
npm install --no-save @fontsource/fredoka
TMPD=/tmp/psy-ents node build4.js /tmp/books 1 2 3   # books 1 to 3
```

`ONLY=art` stops after the pictures, `SPREADS=2,5` redraws only those
spreads (0 is the front cover, 13 the back cover) and `SKIPART=1` rebuilds
the PDFs from pictures already in the output folder. A book takes about two
minutes. Give each parallel build its own `TMPD`.

Checked on 2026-12-24 from this folder: book 1 spread 2, book 7 spread 5
and book 20 spread 12 come out pixel for pixel the same as the finished
pictures.
