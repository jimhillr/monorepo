# Blue Eel live UX audit, 2026-12-19

- Actor: blueeel
- Audit: live-ux
- Target: sparkhill

## Since last look

Better. All nine findings of the [2026-11-29 run](2026-11-29-blueeel-live-ux.md)
were worked: tracing survives turning the device (a right tracing after
portrait to landscape still gets "Great job!"), the practice page fits the
screen on every size, the canvas is sharp, contrast passes, the left-bar
drawer traps focus and closes on Escape with focus back on Menu, every
page has its own title, description, canonical link and one `h1`, the
search and agent files exist, hashed bundles are cached for a year, and
axe runs in the Playwright tests. The wrong-page 404 landed too.

What is new since then is the navigation by role (sparkhill decision
[0007](../decisions/0007-views-by-role.md)) with guardian and expert
views in the same app (standards decision 0044). The learner screens hold
up; the problems this run found are almost all in the new grown-up and
expert views, which no axe or layout test covers yet.

## Scope

Blue Eel, `sparkhill/blue_eel` as released by `sparkhill/blue_eel_cloudflare`.
The deployed site (`blue-eel.jimhillr.com`) is still refused by the audit
sandbox's network policy, so the run built `main` at `004ac9d` the way
release does (`dx bundle --release`, the `_headers` file with its
per-bundle cache rules, `site_files`, `prerender`; not the Bevy screen)
and served it like Pages: `/x` from `x.html`, `404.html` with a 404,
`_headers` applied. Main deploys on every push, so this is the deployed
app unless a deploy failed.

Walked with Playwright 1.66 (Chromium) and axe-core 4.14 on an iPhone 13
in portrait and landscape, an iPhone SE, an iPad (gen 7) and a 1280x800
desktop: all 20 routes (home, the three levels, congratulations, Practice
settings, sign-in, session, learners, sharing, privacy, the eight expert
views signed out, and a wrong address). Then the flows on phone and
desktop: Begin, Start, a right tracing and a scribble; the left bar by
keyboard; the role chip; turning the phone mid-letter; and signing in as
the admin with Auth0 and the API Worker mocked as `e2e/expert.ts` does,
then every left-bar view. Read `src/main.rs`, `src/actor.rs`, the left
bar, share panel, experts' views, `public/assets/experts.css`,
`e2e/axe.spec.ts`, `llms.txt`, `robots.txt`, `sitemap.xml` and
[web.md](../../../standards/docs/web.md).

What works: no horizontal scroll on any learner or grown-up page at any
size, no console errors, CSP violations or failed requests on any page, right
and wrong tracings answered correctly on every size, and the first paint
is the prerendered page.

## Findings

1. **Setup links runs 839 px off a phone's screen** (fix, priority). Each
   mode's `select` grows to its longest option and its grid item has
   `min-width: auto`, so `max-width: 100%` doesn't hold; 209 px too wide
   on desktop, the header stops short, the selects are about 22 px tall.
   Screens `expert-phone-setup-links.png`, `expert-desktop-setup-links.png`.
   [blue-eel-setup-links-fit-screen.md](../../issues/blue-eel-setup-links-fit-screen.md)
2. **Grown-ups are asked about "Standard's practice"** (fix, priority).
   With no student name, the share panel shows the internal learner key
   `DEFAULT_LEARNER`. Screen `phone-settings.png`.
   `blue-eel-share-panel-learner-name.md` (done: `shown_name` in `blue_eel/src/components/share_panel.rs`)
3. **`llms.txt` describes the app before sign-in and sharing** (fix): "needs
   no sign-in", "nothing is sent anywhere", "the settings panel (the menu
   at the top right)". None is true since decisions 0005 to 0007; agents
   repeat it to parents.
   `blue-eel-llms-txt-current.md` (done: `GUEST_VIEWS` and `llms` in `blue_eel_cloudflare/src/site.rs`)
4. **Expert views have two `main` landmarks and missing headings** (fix):
   nested `main.manage-main` on all eight views, no `h1` on Tracings or on
   Learners shared with me while loading or failed, heading-order jumps on
   Practice settings and Privacy; `e2e/axe.spec.ts` covers none of the
   grown-up views.
   [blue-eel-expert-views-landmarks.md](../../issues/blue-eel-expert-views-landmarks.md)
5. **Controls under 44 px and no skip link** (fix): Menu 44x40, Start 41,
   Save, Share and the inputs 38, the sign-in privacy link 17 px in the
   browser's default blue; six rail links before the content by Tab on
   desktop.
   [blue-eel-touch-targets-and-skip-link.md](../../issues/blue-eel-touch-targets-and-skip-link.md)
6. **Experts sign in twice, in two looks** (todo): Sign in, Expert sign-in,
   then a second card on `/experts` in the experts' stylesheet; a reload
   signs them out without a word. Screens `phone-sign-in.png`,
   `phone-experts.png`, `expert-desktop-experts.png`.
   [blue-eel-journeys-2-one-sign-in.md](../../issues/blue-eel-journeys-2-one-sign-in.md) (absorbed the one-expert-sign-in to-do, decision 0008)

Screenshots, `walk.json` and the walk scripts are in the audit inbox
folder (`/mnt/project-files/audits/inbox/2026-12-19-blueeel-live-ux-sparkhill/`),
not in the repo.

## Smaller notes

- The letter page still says "Click start when you are ready to begin."
  on touch screens (noted last run too); "Tap Start" reads better for a
  young learner.
- The left bar mixes Title Case ("Letter Practice") with sentence case
  ("Practice settings", "Sign in"), and its footer says "© 2020" and
  "v0.1.0", neither of which tells anyone what is deployed (`/version.json`
  does).
- The admin's Experts view is titled "People and access" in its `h1`
  while the left bar and page title say Experts; expert page titles end in
  "Blue Eel experts" on six views and "Blue Eel" on two.
- Home and congratulations scroll 20 px in phone landscape; sign-in 11 px
  on an iPhone SE. Not harmful, but the practice pages fit exactly.
- The role chip's popup ("Sign in") has `aria-expanded` but no menu or
  dialog role.
- The ✓ (Done) button shows only an icon; its name is right for screen
  readers, but a new learner gets no word next to it.

## Already tracked

- First-load weight: the release wasm is 2.16 MB, 767 KB gzipped
  (plus 52 KB of JavaScript), measured on this build; the
  `first-load-weight` eval allows 600 KB compressed and was due to fail
  from 2026-12-15. Cloudflare's Brotli may bring it nearer, but it was
  265 KB on 2026-11-29. Splitting the experts' pages out:
  [blue-eel-experts-lazy-bundle.md](../../issues/blue-eel-experts-lazy-bundle.md)
  (backlog; worth raising if the live eval is red).
- Two looks in one app (classic for learners, design system for experts):
  [blue-eel-design-system-default.md](../../issues/blue-eel-design-system-default.md).
- Pinch zoom off (axe `meta-viewport`): SPRK-007's choice, excluded in the
  axe test on purpose.

## Not checked

- The live deploy itself: headers as Cloudflare sends them, Brotli sizes,
  `version.json`, Lighthouse and real-network timings, because the sandbox
  can't reach `blue-eel.jimhillr.com`. The next run should, from a host
  that can.
- Guardian sign-in, sessions and sharing end to end (Auth0 and the API are
  unreachable here; only the expert path was mocked), and the expert views
  with real data: the mock answers `{}`, so each list view showed its
  error state.
- The Bevy practice screen, Safari and real touch hardware; tracings were
  drawn with mouse events in emulated Chromium.
- Every letter, word and capital: the flow was checked on b and c only.
