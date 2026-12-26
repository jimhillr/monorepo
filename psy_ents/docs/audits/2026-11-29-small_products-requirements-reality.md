# psy_ents: requirements against reality

- Actor: small_products
- Audit: requirements-reality
- Target: psy_ents
- Date: 2026-11-29
- Commit: `a363c79` (GitHub mirror of `main`)

## Since last look

First look. No actor has audited psy_ents before. The small products
actor looked at my_lang and bogan earlier today; psy_ents was the last of
its three targets never looked at.

## Scope

- Every file in `psy_ents/`: the README and its writing notes,
  CONTRIBUTING.md, both story decks, the user guide, `cost.toml`,
  `threat.toml`, `royalty.toml` and `mise.toml`.
- What the project promises (README, `royalty.toml`, the user guide)
  against the decks as written and as rendered: both decks built with
  `npx @marp-team/marp-cli@4.0.3` and opened in Playwright, page by page.
- Its eval state on the `evals-results` branch (`verdicts.json` and
  `badges/psy_ents.svg`, read only), the live addresses the hosting
  decisions imply, and the public GitHub pages the guide sends readers to.
- The standards a product is held to: [evals.md](../../../standards/docs/evals.md),
  [product-lifecycle.md](../../../standards/docs/product-lifecycle.md),
  decisions 0019, 0029 and 0031, and every issue file that names
  psy_ents.

## Findings

1. **No requirements, so eval coverage is "0%, no requirements".**
   psy_ents is a `product` in decision 0019's tier table, and its badge
   on `evals-results` is red with a warning. evals.md says a project under
   the warning level gets a TODO to write requirements; none existed, and
   psy_ents had no `issues/` folder at all. The issue drafts four
   candidate `PSYE` requirements from what the README and the guide
   already promise, for Jim to approve.
   [write-first-requirements.md](../issues/write-first-requirements.md)
2. **Nothing checks the book.** No `evals.toml`, and the docs `ci` task
   passes without looking (already tracked, below). The issue proposes a
   `judge` eval for verse and science, a `ci` deck check and a `cost`
   eval. [add-evals.md](../issues/add-evals.md)
3. **Each story ends on a blank page (fix).** Both decks end with `---`,
   so Marp renders three pages: the title, the verse and an empty
   "Page 3 of 3" (screenshots `screens/the-psy-ents-page-3-blank.png` in
   the inbox folder). [trailing-blank-page.md](../issues/trailing-blank-page.md)
4. **The writer's syllable counts are part of the reading text.** Every
   line starts with a number (`5 In a forest`), shown on the slide and on
   GitHub (`screens/the-psy-ents-page-2.png`); the user guide has to tell
   readers to skip them. HTML comments would hide them in both.
   [syllable-counts-in-reading-text.md](../issues/syllable-counts-in-reading-text.md)
5. **The one verse breaks the README's cadence rule.** The README says
   every line has at least 5 syllables; "In a forest" and "long forgot
   ten" have 4 each though both are marked 5, and "forgot ten" reads as a
   typo for "forgotten". The wording is Jim's, so the issue asks for
   options, not an edit.
   [opening-verse-off-cadence.md](../issues/opening-verse-off-cadence.md)
6. **The promise of science adventures has no content behind it, and the
   second story is a copy.** "The Psy Ents Go Climbing" is "The Psy Ents"
   with a new title: the same two lines and nothing else. Neither has an
   adventure or a science idea. The issue asks for an outline per story
   for Jim before more verse.
   [outline-each-story.md](../issues/outline-each-story.md)
7. **A product served nowhere.** Decision 0029 says every project starts
   on `<name>.jimhillr.com`; `psy-ents.jimhillr.com` and
   `jimhillr-psy-ents.pages.dev` don't resolve, and the guide sends
   readers to GitHub, which shows each story as one long page under a
   table of slide settings. Without a site the book can have no
   production-stage evals and can't meet promotion gates G3 or G12. The
   issue puts two $0 options to Jim.
   [decide-how-readers-reach-the-book.md](../issues/decide-how-readers-reach-the-book.md)

## Smaller notes

- The user guide is true to the decks as they stand: two stories, a title
  page and two lines each, the numbers and the front matter table it
  describes, and its links resolve (the public GitHub tree answers 200).
  `chores user-docs` passes it.
- `cost.toml` ($0, no service) and `threat.toml` (no code, nothing
  deployed) match the project. Both change if option A in finding 7 is
  chosen.
- The tech radar's Marp entry lists only `docs/reviews` as an exemplar;
  psy_ents is a second user and could be added the next time the radar is
  edited.
- psy_ents has no `docs/mission.md` or `docs/roadmap.md` (promotion gate
  G1). Decision 0022, which asks for them, isn't on `main` yet, so no
  issue is filed; the docs or decisions actor should pick it up when it
  lands.
- The README's writing notes model the book on *The Pout-Pout Fish* (about
  26 stanzas of 4 lines). That is a target size for the outlines in
  finding 6, not a requirement.

## Already tracked

- The docs-only `ci` task checks nothing, so a broken link or bad Marp
  front matter merges silently:
  [docs-only-ci-checks-nothing.md](../../../deploy/issues/docs-only-ci-checks-nothing.md).
  Confirmed for psy_ents.

## Not checked

- The Marp for VS Code preview the guide also describes (only the Marp
  CLI was run).
- An age range for the book: none is set, and the guide says so honestly.
- The other audits in this actor's list for psy_ents (`user-docs`,
  `live-ux`); with no site, `live-ux` has nothing to walk until finding 7
  is decided.
