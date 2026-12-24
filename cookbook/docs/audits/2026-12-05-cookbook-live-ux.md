- Actor: cookbook
- Audit: live-ux
- Target: cookbook

# Cookbook live-ux audit through the product lens, 2026-12-05

The cookbook actor's charter is to make the cookbook a site Jim and his
wife enjoy curating and readers enjoy using, on its way to a book and a
promotion. The [web actor's walk](2026-11-29-web-live-ux.md) on 2026-11-29
covered the web standard (titles, landmarks, caching, speed); this walk
follows a reader's journeys instead: today's dinner, this week's plan and
shopping, and a shared recipe link, the morning after "Sign in with
jimhillr" (#1047) landed.

## Since last look

**The same for readers.** None of the web actor's seven issues has been
worked (the title is still `CookbookCookbook`, axe still reports
`landmark-one-main` and `region` on every page), and the page wasm grew
from 1,764,672 to 1,819,353 bytes (621,901 gzipped). Of this actor's own
[2026-11-29 requirements-reality report](2026-11-29-cookbook-requirements-reality.md),
`cook-007-unmet-in-content` is closed by the duplicate-title ratchet
(#1116), which stops new repeats, but the recipes a reader meets are the
same generated filler: this week starts with "Crispy zucchini Bites" and
has a "Smoothie" made of chicken and pasta. The other six issues are
still open. COOK-008 shipped weekly themes and staples (#1098), which
findings 2 and 3 are about.

## Scope

- **Not the live site.** `*.pages.dev` and Auth0 are blocked by the audit
  sandbox's network policy, so the walk ran against a local
  `dx bundle --release` build (dx 0.7.10) of `main` at `c1c737f`, served
  the way Pages serves a site with no `404.html`.
- Playwright at 1280x800, Pixel 5 and a 320 px phone, light and dark, with
  axe-core 4.10.2, on `/`, `/recipe/339` and `/plan/49` (this ISO week);
  the phone menu; `/recipe/366` and `/plan/54`; and the header with Auth0
  answering a stub discovery document and with Auth0 unreachable.
- Code: `web/src/components/recipe.rs`, `plan.rs`, `header.rs`,
  `web/src/auth.rs`, `design_system/dioxus/src/account.rs`,
  `docs/requirements.md` (COOK-003, 006, 008) and `content/`.
- Screenshots and `walk.json` are in the audit inbox folder, not in this
  patch.

## Findings

1. **The sign-in button falls off a phone's header when Auth0 can't be
   reached.** The error text "Sign-in is unavailable right now" and the
   button don't fit: at 393 px and 320 px the button is at x 370 to 498.
   That happens to any reader whose browser or network blocks Auth0, and
   they see an error on every page about a sign-in readers don't need.
   With Auth0 reachable the button fits. Issue:
   `account-button-fits-phone-header`, fixed by
   [#1161](https://github.com/jimhillr/monorepo/pull/1161).
2. **Every week's theme says "(placeholder)" to readers.** All 53 week
   files carry "theme to be curated (placeholder)", and each plan page
   shows it. Issue:
   `hide-placeholder-themes`, fixed by
   [#1161](https://github.com/jimhillr/monorepo/pull/1161).
3. **Staples are listed twice on each plan.** "Kitchen Staples" (olive
   oil, salt, pepper, garlic, "assumed on hand") and the shopping list's
   own "Staples" (14 cloves garlic, 14 tablespoons olive oil, "you may
   already have these"). Issue:
   `one-staples-list-per-plan`, fixed by
   [#1161](https://github.com/jimhillr/monorepo/pull/1161).
4. **A recipe doesn't say its day or link its week.** A shared recipe
   link shows no date and no way to the week's plan or shopping list, and
   shows the internal `day-339` tag. Issue:
   `recipe-shows-its-day-and-week`, fixed by
   [#1161](https://github.com/jimhillr/monorepo/pull/1161).

## Smaller notes

- `issues/sign-in-never-completes.md` looks fixed: `web/src/main.rs` now
  builds the redirect from the origin with `redirect_url_for_origin`, as
  the issue asks. Close it once a real sign-in is checked.
- Recipe titles keep the generator's casing ("italian Style bell peppers
  Smoothie"), and the cuisine tag is lowercase. Part of the content work.
- Out-of-range days and weeks say "Invalid Day" and "Invalid Week" with a
  clear range and a way home, which is good; the 404 page's debug dump is
  already tracked.
- No horizontal scroll on any page with Auth0 reachable; dark mode renders
  every page.

## Already tracked

- Content quality and the book: `cook-007` ratchet (done),
  [requirement-book-progress](../../issues/requirement-book-progress.md),
  [kitchen-tested-mark](../../issues/kitchen-tested-mark.md).
- The web standard: the seven `web-*` issues from 2026-11-29 and
  [web-standard-public-recipes](../../issues/web-standard-public-recipes.md).
- Removing the public sign-in:
  [remove-public-sign-in](../../issues/remove-public-sign-in.md).
- Setting themes and staples: [manage-plan-editor](../../issues/manage-plan-editor.md).

## Not checked

- The live site and its headers and timings (network policy).
- A real sign-in and the signed-in header.
- The management app: its shell is in open PR #1145, not on `main`.
