# psy_ents: live UX

- Actor: small_products
- Audit: live-ux
- Target: psy_ents
- Date: 2026-12-19
- Commit: `004ac9d` (GitHub `main`)

## Since last look

Same. The [last report](2026-11-29-small_products-requirements-reality.md)
(requirements-reality, 2026-11-29) filed seven issue files. None has been
worked: no commit has touched `psy_ents/` since, the decks still have two
lines of verse, a trailing blank page and syllable counts in the text, and
the book is still served nowhere. One thing got worse by the rules rather
than the code: Jim's 2026-12-06 rule "GitHub is only a forge" means the
only reading path the guide offers, the repo on GitHub, is now one the
repo forbids for a product.

## Scope

- Every live address a psy_ents site would have: `psy-ents.jimhillr.com`,
  `jimhillr-psy-ents.pages.dev` and the underscore spellings. None is
  declared in `infra/`, `standards/resources.toml`, a workflow or a deploy
  task (`psy_ents/mise.toml` uses the docs tasks, whose `deploy` echoes
  "nothing to deploy"). This sandbox's proxy refuses all four hosts, so
  the check is against the repo, not DNS.
- What readers reach today, per the [user guide](../user/README.md): the
  `psy_ents` folder, both stories and the guide on github.com, walked
  with Playwright on an iPhone 13 and a 1366x900 desktop.
- What option A of [decide-how-readers-reach-the-book](../../issues/decide-how-readers-reach-the-book.md)
  would publish: both decks built with `@marp-team/marp-cli@4.0.3`,
  walked page by page with the arrow keys on phone, tablet (1024x768) and
  desktop, with axe-core 4 run on each.
- Screenshots and `walk.json` are in the inbox folder
  `2026-12-19-small_products-live-ux-psy_ents/`, not in this patch.

## Findings

1. **The only way to read the book breaks the GitHub rule.** The guide's
   "Getting started" sends readers to github.com, which AGENTS.md has
   forbidden for products since 2026-12-06 ("GitHub is only a forge", and
   "Applications never link to GitHub"). Option B of the open decision,
   "keep it in the repo", no longer fits, so the issue is rewritten with
   a new option B (stop offering a reading path until the first story is
   done) beside option A (a Pages site), both $0.
   [decide-how-readers-reach-the-book.md](../../issues/decide-how-readers-reach-the-book.md)
2. **A built story has no title and no language.** The Marp HTML has an
   empty `<title>` and takes `lang` from the build machine's locale
   (`POSIX` here). axe: `document-title`, `html-lang-valid` and
   `valid-lang`, all serious, on every deck at every viewport, plus one
   moderate `region`. Two front matter lines fix it.
   [deck-title-and-lang.md](../../issues/deck-title-and-lang.md)
3. **A page is a quarter of a phone screen.** The 16:9 `uncover` page on
   an upright phone is letterboxed to about 220 of 844 pixels
   (`phone-marp-story1.png`). A picture book read on a phone or tablet
   needs a page size chosen for it before the first site build.
   [picture-book-page-size.md](../../issues/picture-book-page-size.md)

## Smaller notes

- The Marp viewer itself works: arrow keys, the on-screen buttons and
  `#n` page links turn pages, "Page n of 3" updates, no console errors
  and no horizontal overflow at any viewport.
- The GitHub pages answered 200 but rendered unstyled, because the proxy
  refuses `github.githubassets.com`; their layout wasn't judged. Their
  text matches the guide: the front matter table, then the title, then
  "5 In a forest 5 long forgot ten" run together on one line, because
  GitHub joins the two verse lines into one paragraph. That is one more
  reason finding 1 matters, and goes away with the syllable-count fix.
- The [web standard](../../../standards/docs/web.md) (search, `llms.txt`,
  Core Web Vitals) has nothing to apply to until a site exists; option A
  should add psy_ents to `standards/web.toml` when it ships.

## Already tracked

- Each story ends on a blank "Page 3 of 3" (`tablet-marp-a-page-3.png`):
  [trailing-blank-page.md](../../issues/trailing-blank-page.md), still open.
- Syllable counts in the reading text (`tablet-marp-a-page-2.png`):
  [syllable-counts-in-reading-text.md](../../issues/syllable-counts-in-reading-text.md).
- The second story is a copy of the first:
  [outline-each-story.md](../../issues/outline-each-story.md).
- Nothing checks a deck in CI: [add-evals.md](../../issues/add-evals.md)
  and [docs-only-ci-checks-nothing.md](../../../deploy/issues/docs-only-ci-checks-nothing.md).

## Not checked

- A deployed site: there is none, so no live flows, Lighthouse, headers or
  `/version.json`.
- GitHub's styled rendering on a phone (asset host refused here).
- Screen reader output beyond axe, and the Marp for VS Code preview.
- The `user-docs` audit, the one this actor hasn't run on psy_ents yet.
