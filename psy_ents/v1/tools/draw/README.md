# The drawing scripts (Node, a marked exception)

These 17 files drew draft 1 of the series in December 2026. They are
JavaScript, which breaks the repo's rule that all code is Rust
(`standards/docs/README.md`, "Languages"). Jim chose on 2026-12-22 to keep
them here as a marked exception so the session's work is not lost. They
are kept for reference and to rebuild the books until the tool is ported
([port-drawing-tool-to-rust](../../../issues/port-drawing-tool-to-rust.md)).
Do not grow them: new drawing work goes into the Rust port.

Nothing in CI or the project's `mise` tasks runs them.

## Files

| File | What it is |
| --- | --- |
| `books1.js`, `books2.js` | The words: for each book its title, cast, and per spread the science word, the verse and a picture note |
| `mkms.js` | Writes `psy_ents/v1/manuscripts/` from the words and checks their shape |
| `lib.js`, `kit.js` | The drawing kit: the eleven ents, people, powers, animals and props, all as SVG strings |
| `b01.js` to `b11.js` | One book each: 12 functions, one per spread, and the cover |
| `build2.js` | Lays the verse over the art and writes the SVG, PNG and PDF files |

## Running them

They need Node, Google Chrome, poppler (`pdftoppm`, `pdfunite`) and the
Fredoka font:

```bash
cd psy_ents/v1/tools/draw
npm install --no-save @fontsource/fredoka
node mkms.js ../../manuscripts          # rewrite the manuscripts
node build2.js /tmp/books 300 1 2 11    # build books 1, 2 and 11 at 300 dpi
```

`build2.js <outDir> <dpi> <book numbers>` writes, per book, the print PDF,
the review PDF (`-spreads`), the booklet PDF (`-booklet`), `art/svg`,
`art/png` and `pages/svg`. `REVIEW_ONLY=1` skips the PNG files. `SHEET=40`
also writes small PNG files of each worded spread into `check/` for a
quick look. What each output is for is in
[series-production.md](../../../docs/series-production.md).

The SVG art in `psy_ents/v1/art/` is the `art/svg` output with the embedded
font removed, and the PNG files beside it are the `art/png` output.
