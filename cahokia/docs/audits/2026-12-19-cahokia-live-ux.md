- Actor: cahokia
- Audit: live-ux
- Target: cahokia

# Cahokia: live UX (2026-12-19)

## Since last look

This actor's earlier looks were the [risk audit of 2026-11-29](2026-11-29-cahokia-risk.md)
and a requirements-reality audit on 2026-12-05 that is still waiting in
the audit inbox for harvest. This is its first live UX walk. The web app's
code has not changed since 2026-12-05, so nothing is better or worse
since then; what this run adds is how the app holds up on real screens,
keyboards and the [web standard](../../../standards/docs/web.md), which
the earlier audits didn't cover. None of the risk audit's issues are
closed yet.

## Scope

Cahokia's web app, `cahokia/web`, as deployed by `cahokia/cloudflare` to
<https://cahokia.jimhillr.com>. The live host (and `jimhillr-cahokia.pages.dev`)
can't be reached from the audit sandbox (the network policy refuses both,
as [git-hooks.md](../../../standards/docs/git-hooks.md) notes), so the run
built `main` at `004ac9d` with `dx bundle --platform web --release` (dx
0.7.3, as `web/mise.toml` pins) and served `dist/public` the way Pages
does: the `_headers` file applied and `index.html` for every unknown path,
since the bundle has no `404.html`. Main deploys on every push, so this is
the deployed app unless a deploy failed.

Walked with Playwright and axe-core 4.10 on an iPhone 13, an iPad (gen 7)
and a 1280x800 desktop: Home, About, History, Explore, Family Tree, a
trailing-slash address and an unknown one; the ☰ sidebar by mouse, touch
and keyboard; the Tab order from the top of the page; tapping a person on
the phone; and the first paint with the wasm held back. Read
`web/src/main.rs`, `web/src/views/`, `web/index.html`, `web/Dioxus.toml`,
`web/public/_headers`, the `ui` components and their CSS, the workspace
`Cargo.toml` and the [user guide](../user/README.md).

Screenshots and the raw walk (`walk.json`) are in the inbox folder,
`audits/inbox/2026-12-19-cahokia-live-ux-cahokia/screens/`, not in the repo.

## Findings

1. **An unknown address shows the router's raw error, with status 200.**
   `/no-such-page` renders "Failed to parse route Route did not match:
   Attempted Matches: ..." in red monospace on a white page, with no
   header and no way back, and axe flags its contrast. Pages falls back to
   `index.html`, so the status is 200 (WEB-106).
   [unknown-address-shows-router-error](../../web/issues/unknown-address-shows-router-error.md)
2. **The family tree is hidden behind the menu.** The top bar links four
   pages about the ancient city; the tree, the app's only feature, is
   reachable only from the ☰ sidebar, and the home page's "Discover your
   ancestors!" has nothing to press.
   [family-tree-hidden-behind-menu](../../web/issues/family-tree-hidden-behind-menu.md)
3. **The closed sidebar traps keyboard focus off-screen.** It is moved
   off-screen with `right: -300px` but stays focusable, so Tab goes
   through three selects, a link and Close that can't be seen (steps 7 to
   11 of the Tab order). The ☰ toggle has no label or `aria-expanded`,
   and Escape doesn't close the panel.
   [sidebar-keyboard-and-screen-reader](../../ui/issues/sidebar-keyboard-and-screen-reader.md)
4. **The Sign in icon is invisible.** Cahokia's `#navbar button` rule
   fills AccountButton with the accent color, the same color the avatar
   is drawn in (rgb(154, 70, 58) on rgb(140, 82, 59), about 1.1:1).
   [sign-in-avatar-invisible](../../ui/issues/sign-in-avatar-invisible.md)
5. **Every page is titled "CahokiaCahokia", with no description.** dx
   writes `Dioxus.toml`'s title into a `<title>` that already has it, and
   no route sets its own (WEB-101).
   [page-titles-and-descriptions](../../web/issues/page-titles-and-descriptions.md)
6. **The page is blank until the wasm runs.** `index.html` is an empty
   `<div id="main">`; with the wasm held back, the page stays white with
   no text at all (WEB-306, WEB-201).
   [blank-until-wasm-loads](../../web/issues/blank-until-wasm-loads.md)
7. **The wasm is 980 KB gzip, over the 600 KB budget, with no size
   profile.** 3.5 MB raw; the workspace has no release profile for size
   (WEB-304, WEB-307).
   [web-release-size-budget](../../issues/web-release-size-budget.md)
8. **The tree is unreadable on a phone.** The header, wrapped links and
   sign-in band take 300px of a 664px screen, the frame starts at 509px,
   and Fit's 35% renders names about 7px tall.
   [family-tree-readable-on-phones](../../ui/issues/family-tree-readable-on-phones.md)
9. **Placeholder pages promise features that don't exist.** Explore
   lists virtual tours, artifact galleries and more "interactive
   features"; About and History are about the ancient city, not the app.
   [placeholder-pages-promise-missing-features](../../web/issues/placeholder-pages-promise-missing-features.md)
10. **No `main` landmark and two unlabeled navs.** axe reports
    `landmark-one-main`, `landmark-unique` and `region` (moderate) on
    every page, on every device (WEB-204).
    [landmarks-main-and-nav-labels](../../web/issues/landmarks-main-and-nav-labels.md)

## Smaller notes

- No page overflows sideways on any of the three devices, and axe found
  no serious or critical issue on the real pages (only the router error
  page's contrast).
- The tree itself is in good shape: every person is a labeled, tabbable
  button, the zoom level and focus summary are live regions, and tapping
  a person on the phone highlights the lineage and says so ("Highlighting
  Eleanor Price's 4 ancestors and no descendants.").
- `/family-tree/` with a trailing slash works.
- The app fetches `https://account.jimhillr.com/.well-known/openid-configuration`
  on every page load, before anyone asks to sign in. It is a request to our
  own sign-in host, not a third party, so not a finding, but a lazy fetch
  on the first Sign in press would save a request on every visit.
- Fit has no `aria-label`; its text is clear enough.
- The canonical link is right on every route.

## Already tracked

- `X-Robots-Tag: noindex` and a disallow-all `robots.txt` for cahokia:
  [issues/web-standard-private-noindex.md](../../../issues/web-standard-private-noindex.md).
  Neither is in `_headers` or the bundle yet.
- The site list that says whether cahokia is a public or private site:
  [issues/web-standard-phase-1-site-list.md](../../../issues/web-standard-phase-1-site-list.md)
  (`standards/web.toml` doesn't exist yet).
- Lighthouse CI that would catch findings 5 to 7:
  [issues/web-standard-phase-2-lighthouse-ci.md](../../../issues/web-standard-phase-2-lighthouse-ci.md).
- Sign-out and the signed-in state:
  [web-sign-out-and-signed-in-state](../../web/issues/web-sign-out-and-signed-in-state.md).
- Missing `Permissions-Policy` and COOP headers:
  [permissions-policy-and-coop-headers](../../web/issues/permissions-policy-and-coop-headers.md).

## Not checked

- The live site itself, and anything only it has: the real `_headers`
  as Cloudflare serves them, the Web Analytics beacon, `/version.json`,
  and real network timings.
- Signing in. The sandbox can't reach `account.jimhillr.com`, so the
  account button showed "Sign-in is unavailable right now"; that is the
  sandbox, not the site.
- Firefox and WebKit (Chromium only), real touch gestures (pinch, drag)
  beyond a tap, and the desktop and mobile apps.
- Lighthouse scores; the walk measured sizes and first paint directly.
