# Version 3 books

The twenty version 3 books, final since 2026-12-23. Each folder holds three
files:

| File | For | Shape |
| --- | --- | --- |
| `<book>.pdf` | The printer | 28 pages, 6.75 inches square with bleed |
| `<book>-spreads.pdf` | Reading on screen | 14 pages: the covers side by side, the 12 spreads, then the "Meet the Psy-Ents" and "More Psy-Ents adventures" pages |
| `<book>-booklet.pdf` | Hand-out samples from a home printer | 7 letter sheets, two-sided, flipped on the short edge, folded and stapled |

They are Git LFS files, so a clone holds only pointers. To get one book:

```bash
git lfs pull --include "psy_ents/v3/books/01-go-climbing/*" --exclude ""
```

The pictures alone are in [art](../art/README.md) and the words in
[the manuscripts](../manuscripts/README.md). The two PDFs that join all
twenty books are not here; `pdfunite` makes them from the per-book files.

## Known gaps, for version 4

- Some hidden things sit in a different spot or spread than the
  manuscript's list says, and some books miss the number count.
- In water scenes (books 2, 11 and 12) the ladybug's little plant grows out
  of the water.
- Hands and faces drawn very large are plain shapes, and a few spreads are
  sparse, such as the open sea in book 2.
- Book 11: the divers in spreads 3 and 4 have no masks, and a squirrel sits
  under water.
- Book 1: the anchor verse says "A metal bolt" while the picture shows
  three.
- Arrows for gravity, tension and energy are drawn as diagram marks in the
  air.
- The PDFs use lighter copies of the pictures so each file stays small.
