# The Psy Ents

[![Eval coverage](https://raw.githubusercontent.com/jimhillr/monorepo/evals-results/badges/psy_ents.svg)](https://github.com/jimhillr/monorepo/blob/evals-results/verdicts.json)

The Psy Ents is a children's book. Its main characters are psychic tree
creatures (ents) who learn about science on their wild adventures. The name
is a play on words: "Psy Ents" sounds like "science", and the ents are
psychic ("psy").

People read the twenty finished books at <https://psy-ents.jimhillr.com>, a
flip book for each: [site/](site/README.md).

Each early story is a [Marp](https://marp.app/) slide deck, one deck per story:

- [The Psy Ents](The%20Psy%20Ents.md)
- [The Psy Ents Go Climbing](The%20Psy%20Ents%20Go%20Climbing.md)

## The picture book series (December 2026)

Jim's plan for a series of eleven picture books for ages 3 to 5, each teaching
ten science words through an outdoor activity, 110 words in all. In these
drafts the name is written "The Psy-Ents". That was version 1; version 2
has sixteen books. [Version 3](v3/README.md), twenty books, is final (Jim,
2026-12-23). The book PDFs
and pictures are Git LFS files:
[how to get one](docs/series-production.md#where-things-are).

- [Decision 0001](docs/decisions/0001-picture-book-series.md): what Jim chose,
  in his words, and what is still open.
- [How the books are made](docs/series-production.md): page sizes, the layout
  rules, the PDF kinds and what has been checked.
- [Version 2 brainstorm](docs/plans/2026-12-series-v2-brainstorm.md): new
  adventures with geology, real stories and Easter eggs that Jim picked from.
- [Version 4 books](v4/books/README.md): the twenty painted books, each as a PDF
  to read and a booklet to print.
- [Version 3 books](v3/books/README.md): the twenty final books as print,
  review and booklet PDFs, with [the pictures alone](v3/art/README.md).
- [Version 2 books](v2/books/README.md): the sixteen books as print,
  review and booklet PDFs, with [the pictures alone](v2/art/README.md).
- [Version 2 manuscripts](v2/manuscripts/README.md): sixteen books in
  verse, each with a story, picture notes and its hidden things.
- [Version 2 plan](docs/plans/2026-12-series-v2-plan.md): a discipline for
  each of sixteen books, the re-fitted words, a story outline per book and
  the Easter eggs.
- [The series plan](docs/plans/2026-12-series-v1.md): the rules, the
  eleven ents and their powers, and the eleven books with their 110 topics.
- [The eleven manuscripts](v1/manuscripts/README.md): the words, in rhyming iambic
  verse, about 360 words and 12 spreads each.
- [The art](v1/art/): the pictures without words, one SVG and one 300 dpi PNG
  per two-page spread plus the two covers, in one folder per book.
- [The books](v1/books/): per book the print PDF, the review PDF with whole
  spreads, and the fold-and-staple booklet PDF.

Everything a version produces lives in its own folder (`v1/`, `v2/`, `v3/`). Later versions
get their own folder and the old ones are kept (Jim, 2026-12-22).

The two Marp decks above are the earlier start and are unchanged. The [Node scripts that drew the art](v1/tools/draw/README.md) are a marked
exception until they are ported to Rust
([port-drawing-tool-to-rust](issues/port-drawing-tool-to-rust.md)).

The [user guide](docs/user/README.md) says how to read the stories, and
[CONTRIBUTING.md](CONTRIBUTING.md) how to write and preview one.

## Writing notes

Pout pout fish is approximately 26 stanzas with each stanza of 4 lines.

The cadence is approximately 5, 5, 7, 7 syllables. Sometimes 5,6,5,5 or 5,6,7,5, but always at least 5.

There is a nice pattern of "blub", "blub", "blub". Try to find a simple thing to include on pages in between the longer stanzas!
