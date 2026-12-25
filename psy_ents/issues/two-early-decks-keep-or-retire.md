---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Ask Jim whether to retire the two early Marp decks, `The Psy Ents.md` and `The Psy Ents Go Climbing.md`. Each is a title and the same two lines of verse, from before the series; [decision 0001](../docs/decisions/0001-picture-book-series.md) says the README's syllable cadence describes them, "not this series", and Go Climbing is now book 1 of twenty finished ones. Recommended: delete both decks, "Writing notes" in the README and the Marp steps in [CONTRIBUTING.md](../CONTRIBUTING.md), and rewrite the [user guide](../docs/user/README.md) around the version 3 books. Git keeps the decks. $0, one docs PR.

If he keeps them, fix these in one PR (this file replaces their five to-dos):

- **Blank last page.** Each deck ends with a `---` after the last verse, so Marp makes an empty page 3 of 3. Delete it.
- **No title or language.** Built as HTML, a deck has an empty `<title>` and `lang="POSIX"`, three serious axe violations. Add `title:` and `lang: en-US` to the front matter.
- **Syllable counts in the reading text.** `5 In a forest` shows the 5 to the reader. Move the counts into HTML comments (`In a forest <!-- 5 -->`) and drop the guide's help item about them.
- **Two lines off the cadence.** "In a forest" and "long forgot ten" have 4 syllables, not the 5 marked, and "forgot ten" reads as a typo. The words are Jim's: offer two or three 5-syllable versions and change them only to the one he picks.
- **"Read it as slides" doesn't work as written.** The VS Code preview scrolls, it doesn't page. `npx @marp-team/marp-cli "The Psy Ents.md" -o "The Psy Ents.html"` makes one file any browser opens, where the arrow keys turn the pages.

Found by the small_products audits of [2026-11-29](../docs/audits/2026-11-29-small_products-requirements-reality.md), [2026-12-05](../docs/audits/2026-12-05-small_products-user-docs.md) and [2026-12-19](../docs/audits/2026-12-19-small_products-live-ux.md), and put together by the decisions actor on 2026-12-24.
