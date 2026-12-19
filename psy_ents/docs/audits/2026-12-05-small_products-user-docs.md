# psy_ents: user guide against the book

- Actor: small_products
- Audit: user-docs
- Target: psy_ents
- Date: 2026-12-05
- Commit: `c1c737f` (`main`)

Charter: move the younger products toward their first requirements,
evals and users. Rules read:
[product-lifecycle.md](../../../standards/docs/product-lifecycle.md),
[evals.md](../../../standards/docs/evals.md) and "User docs" in
[documentation.md](../../../standards/docs/documentation.md#user-docs).

## Since last look

Same. This actor's
[requirements-reality audit](2026-11-29-small_products-requirements-reality.md)
of 2026-11-29 filed seven issues; none has been worked, and the decks are
unchanged: both still end on a blank page and still show the writer's
syllable counts. The guide was already true to the decks then and still
is, except for the slide-reading steps below, which that audit did not
follow.

## Scope

- The whole [user guide](../user/README.md), followed step by step as a
  parent who has been sent the book: the GitHub folder and story pages
  (both answer 200), the README's story list, and both ways the guide
  gives to read a story as slides.
- `The Psy Ents.md` built with `npx @marp-team/marp-cli@latest` (4.5.1,
  marp-core 4.4.0) to HTML and walked in Playwright: 3 pages, the arrow
  keys turn them, a page counter and full-screen button show, page 3 is
  blank (`screens/psy-ents-page-*.png` in the inbox folder).
- The Marp for VS Code README, for what its preview does.
- The guide's Getting help items against what a reader sees, and the
  README, CONTRIBUTING.md and every issue file in `psy_ents/issues/`.

## Findings

1. **"Read it as slides" doesn't page (fix).** The guide's first route,
   the Marp for VS Code preview, is a scrolling Markdown preview with every
   page in a column, so "use the arrow keys to turn the pages" doesn't
   happen there; its second, `marp-cli --preview`, needs a browser the CLI
   can find and opens its own window. Exporting one HTML file and opening
   it in any browser works, with arrow keys and a full-screen button, and
   is the route the guide should give, in words for a parent rather than
   a developer.
   [guide-read-as-slides-steps](../../issues/guide-read-as-slides-steps.md)

## Smaller notes

- Getting help doesn't mention that each story ends on a blank page
  ("Page 3 of 3"). Fixing the decks
  ([trailing-blank-page](../../issues/trailing-blank-page.md)) is better
  than documenting it, so no issue was filed.
- "No age has been set" is said twice, under "Who it's for" and "How to
  know what age it suits". Harmless; tidy it when the guide is next
  edited.
- [write-requirements](../../issues/write-requirements.md) (2026-11-28,
  evals roadmap) and
  [write-first-requirements](../../issues/write-first-requirements.md)
  (2026-11-29) ask for the same `docs/requirements.md`; the later one
  carries the candidate requirements. An `issue-backlog` look should fold
  the first into the second.
- The guide's sections, order and links pass DOC-005 to DOC-008.

## Already tracked

- Readers reach the book only through GitHub, which shows each story as
  one long page:
  [decide-how-readers-reach-the-book](../../issues/decide-how-readers-reach-the-book.md).
- Syllable counts in the text and the Getting help item about them:
  [syllable-counts-in-reading-text](../../issues/syllable-counts-in-reading-text.md).
- The blank last page: [trailing-blank-page](../../issues/trailing-blank-page.md).
- Getting help sends reports to "the person who shared the book", like
  most guides, because there is no feedback channel yet: the user feedback
  roadmap ([phase 4](../../../issues/user-feedback-phase-4-feedback-widget-worker.md),
  [phase 5](../../../issues/user-feedback-phase-5-support-requests.md)).

## Not checked

- The Marp for VS Code extension itself, run in VS Code: the marketplace
  page is blocked by the sandbox's network policy, so its preview was
  judged from the extension's README.
- `marp-cli --preview` on a desktop: the sandbox has no display.
