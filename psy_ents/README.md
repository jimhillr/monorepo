# The Psy Ents

[![Eval coverage](https://raw.githubusercontent.com/jimhillr/monorepo/evals-results/badges/psy_ents.svg)](https://github.com/jimhillr/monorepo/blob/evals-results/verdicts.json)

The Psy Ents is a children's book. Its main characters are psychic tree
creatures (ents) who learn about science on their wild adventures. The name
is a play on words: "Psy Ents" sounds like "science", and the ents are
psychic ("psy").

Each story is a [Marp](https://marp.app/) slide deck, one deck per story:

- [The Psy Ents](The%20Psy%20Ents.md)
- [The Psy Ents Go Climbing](The%20Psy%20Ents%20Go%20Climbing.md)

## The picture book series (draft 1, December 2026)

Jim's plan for a series of eleven picture books for ages 3 to 5, each teaching
ten science words through an outdoor activity, 110 words in all. In these
drafts the name is written "The Psy-Ents".

- [Decision 0001](docs/decisions/0001-picture-book-series.md): what Jim chose,
  in his words, and what is still open.
- [How the books are made](docs/series-production.md): page sizes, the layout
  rules, the PDF kinds and what has been checked.
- [The series plan](docs/plans/2026-12-ten-book-series.md): the rules, the
  eleven ents and their powers, and the eleven books with their 110 topics.
- [The eleven manuscripts](manuscripts/README.md): the words, in rhyming iambic
  verse, about 360 words and 12 spreads each.
- [The art](art/): the pictures without words, one SVG per two-page spread
  plus the two covers, in one folder per book.

The two Marp decks above are the earlier start and are unchanged. The print
PDFs are not in the repo yet
([decide-where-print-files-live](issues/decide-where-print-files-live.md)),
and the [Node scripts that drew the art](tools/draw/README.md) are a marked
exception until they are ported to Rust
([port-drawing-tool-to-rust](issues/port-drawing-tool-to-rust.md)).

The [user guide](docs/user/README.md) says how to read the stories, and
[CONTRIBUTING.md](CONTRIBUTING.md) how to write and preview one.

## Writing notes

Pout pout fish is approximately 26 stanzas with each stanza of 4 lines.

The cadence is approximately 5, 5, 7, 7 syllables. Sometimes 5,6,5,5 or 5,6,7,5, but always at least 5.

There is a nice pattern of "blub", "blub", "blub". Try to find a simple thing to include on pages in between the longer stanzas!
