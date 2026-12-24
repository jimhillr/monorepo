# How the series books are made

State on 2026-12-22, after versions 1 and 2. Jim, 2026-12-22: every
version lives in its own folder (`v1/`, `v2/`, `v3/`) and old ones are kept.
Version 3 is final (Jim, 2026-12-23). Its words and scripts are in
[v3/](../v3/README.md); the finished books are still to be added
([v3-books-into-the-repo](../issues/v3-books-into-the-repo.md)).

The PDF, PNG and JPEG files are Git LFS files: a clone holds only pointers
until you ask for one ([big files](../../standards/docs/big-files.md)). Add
new ones the same way. To get one book:

```bash
git lfs pull --include "psy_ents/v2/books/01-go-climbing/*" --exclude ""
```

The choices behind the books are in [decision 0001](decisions/0001-picture-book-series.md).

## Where things are

| What | Where |
| --- | --- |
| The plan: rules, ents, books, 110 words | [docs/plans/2026-12-series-v1.md](plans/2026-12-series-v1.md) |
| The words, one file per book | [manuscripts/](../v1/manuscripts/README.md) |
| The pictures without words, one SVG and one 300 dpi PNG per spread | [art/](../v1/art/README.md) |
| The drawing scripts (Node, a marked exception) | [tools/draw/](../v1/tools/draw/README.md) |
| Print, review and booklet PDFs, one folder per book | [v1/books/](../v1/books/) |
| The two joined PDFs (all spreads, all booklets) | Not in the repo. Join the per-book files with `pdfunite` |

## The page

- A page is 6.5 inches square with 0.125 inch bleed on every edge. The
  art is drawn at 100 units to the inch, so a two-page spread is 1325 by
  675 units and the fold is at x = 662.5.
- A book is a front cover, 12 spreads (24 pages) and a back cover.
  Spread 1 opens the day and meets the ents, spreads 2 to 11 carry one
  science word each, and spread 12 ends the day.
- The verse sits in a cream panel at the top of the left-hand page, at
  most 25 units high per line, shrunk to fit the longest line.
- Under the panel an orange badge with a magnifying glass names the
  spread's science word. The same word is orange in the verse.
- Purple is kept for the pretend powers: glows, sparkles, dotted rings
  and dotted windows. Nothing real is drawn in purple.
- Spread 12 has a "Real or pretend?" panel on the right-hand page, so its
  picture stays in the lower third of that page.
- The front cover carries the title, "by Jim Hill" and a round "N of 11"
  badge. The back cover lists the book's ten words.
- The font is Fredoka (SIL Open Font License).

## The files built for each book

| File | For | Shape |
| --- | --- | --- |
| `<book>.pdf` | The printer | 26 pages, one page per page, with bleed |
| `<book>-spreads.pdf` | Reading on screen | 13 pages. Covers side by side, then each spread whole, with a dashed line at the fold |
| `<book>-booklet.pdf` | Hand-out samples from a home printer | 7 letter sheets, landscape, two-sided, flipped on the short edge, folded and stapled. Pages are 5.25 inches square |
| `art/png`, `art/svg` | Reuse | The pictures without words |

`the-psy-ents-all-spreads.pdf` (143 pages) and
`the-psy-ents-all-booklets.pdf` (154 sides) join all eleven.

### Booklet page order

A stapled booklet needs a page count that divides by 4. The book has 26
pages, so the booklet has 28: the front cover, the 24 story pages, a
"Meet the Psy-Ents" page, a "More Psy-Ents adventures" page and the back
cover. Story page 1 sits inside the front cover so that every spread
still faces itself. Sheet `i` (from 0) has pages `28 - 2i` and `2i + 1`
on the front and `2i + 2` and `27 - 2i` on the back, so the two numbers
on a side always add up to 29. Each panel is labeled with its booklet
page number.

## How it was drawn

A Node script drew every picture as SVG from a shared kit (the ents, the
people, the powers and the props) and one file of scenes per book.
Headless Chrome turned the pages into PDF and `pdftoppm` made the PNG
images. The scripts are in [tools/draw/](../v1/tools/draw/README.md) as an exception
to the Rust-only rule that Jim allowed on 2026-12-22. They are to be ported
([port-drawing-tool-to-rust](../issues/port-drawing-tool-to-rust.md)).

The words came from two data files (title, cast, and for each spread the
word, the verse and a picture note), and a second script wrote the
manuscript files from them and checked that every book has 12 spreads
and 10 words, that no word repeats across the series, and that each word
is marked in its verse.

## What was checked, and what was not

- Every spread of every book was looked at as a small image of the built
  page. Small overlaps can remain.
- The print PDFs were checked for 26 pages, 486 point pages and embedded
  fonts.
- The meter was checked by ear only. A syllable counter gave too many
  false alarms on words such as "squeezed".
- The booklet page order was checked on screen. Nobody has printed and
  folded one yet.
- No child or teacher has read the science lines. They are short on
  purpose and want a check by someone who teaches this age.

## Known rough spots in draft 1

- Book 1's first version (5 science words, single pages) was replaced by
  the ten-word version. The old files remain in the project files under
  `psy-ents/go-climbing/`.
- The series plan's file name still says "ten-book".
- The subject tally in the plan covers the first 100 words only.
- The files written to the Claude project files get a provenance block
  added to each SVG on every write, so copying unchanged art into the
  repo again shows changes that are not real. Copy only the books that
  changed.

## Version 2 (art draft 1, 2026-12-22)

Version 2 keeps the page, the three files per book and the booklet page
order described above. What changed:

- Sixteen books, so the cover badge says "N of 16" and the booklet's
  "More Psy-Ents adventures" page lists sixteen titles.
- The pictures are JPEG, not SVG and PNG. The watercolor look comes from
  SVG filters that only a browser draws, so Chrome takes a screenshot of
  each spread at 200 dots per inch and the words are laid over it as
  sharp text. The scripts are in
  [v2/tools/draw/](../v2/tools/draw/README.md).
- A round zoom with an orange ring is a real close-up. Purple dotted
  rings and windows are still only for the pretend powers.
- The hidden things are added by the build script from a short list per
  book, so they are not part of each scene's own drawing.
- Where things are: [v2/books/](../v2/books/README.md),
  [v2/art/](../v2/art/README.md),
  [v2/manuscripts/](../v2/manuscripts/README.md).

What was checked: every spread was looked at as a small image, first
without words and then the covers and last spreads with words. The print
PDFs have 26 pages of 486 points, the spreads PDFs 13 pages and the
booklets 14 sides. Nobody has printed one. The known gaps are listed in
[v2/books/README.md](../v2/books/README.md).

## Version 3 (final, 2026-12-23)

Version 3 keeps the page and the three files per book. What changed:

- Twenty books, so the cover badge says "N of 20" and the booklet lists
  twenty titles.
- The "Meet the Psy-Ents" and "More Psy-Ents adventures" pages are in all
  three files, so the print PDF has 28 pages and the spreads PDF has 14.
- The verse panel moves from spread to spread. Its place comes from the
  "words:" note in the manuscript.
- The build lists figures that overlap, sit under the verse or stand on
  the fold. The list is for a person to read, not a gate.
- [The nit log](../v3/nits.md) holds the drawing rules that came out of
  Jim's close review of book 1, and what the build still can't check.
- Where things are: [v3/README.md](../v3/README.md).
