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
| `draw/layers.js` | Named layers for version 4, off unless `ONLY=svg` |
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

## Layers for version 4

`ONLY=svg` draws no pictures and needs no Chrome. It writes each spread as
`<book>/svg/NN-spread.svg` and the covers as `00-front-cover.svg` and
`13-back-cover.svg`, tagged for
[`psy-ents art scaffold`](../../cli/README.md#scaffold), and the Meet
page's hidden thing as `<book>/svg/clue.svg`:

```bash
ONLY=svg node build4.js /tmp/books 1
cargo run --release --manifest-path ../../../cli/Cargo.toml -- art scaffold \
  --books ../../manuscripts/books.json --book 1 --kit /tmp/books/01-go-climbing/svg
```

- **Tagged by the helpers:** every psy-ent, every person with an `id`, the
  zooms, lenses and cards (`diagram`), the arrows outside them (`arrows`),
  the magic windows, star streams and glows (`powers`), the hidden things
  (`eggs`), and the leaves in the corners (`front`).
- **Tagged by hand in the book's file:** `front(...)` for something drawn
  over a figure, and `figure(id, ...)` for something a figure wears. The
  scaffold's drift check shows where one is missing.
- `arrows`, `powers` and `eggs` are drawn on top with no SVG filter, so the
  book step keeps them vector. Their ink outline is a wider copy underneath,
  and a glow is a gradient that leaves the figure inside it clear.
- **Which one to use:** `figure(id, ...)` for what a person holds, for a
  close-up of only their hand or face, and when someone drawn later stands
  in front of it. `front(...)` covers every figure.
  `frontExcept(art, x, y, w, h)`, from `layers.js`, is `front` with a box
  left out for a figure that stands in front of the scenery.

Without `ONLY=svg` the tags are left out and the drawings are the finished
version 3 ones.
