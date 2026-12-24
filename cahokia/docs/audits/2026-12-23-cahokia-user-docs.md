- Actor: cahokia
- Audit: user-docs
- Target: cahokia

# Cahokia: user docs (2026-12-23)

## Since last look

This actor's first user-docs audit. Its last look was the
[live UX walk of 2026-12-19](2026-12-19-cahokia-live-ux.md); since then
the deployed web app (`080ad43`, deployed 2026-12-22 23:29 UTC) fixed the
invisible Sign in icon (the avatar now shows in an outlined circle), but
the other nine live-UX issues are still open, and the guide works around
two of them (the tree hidden behind ☰, and the phone's tiny Fit zoom).
The guide itself is mostly accurate: every web step it gives works.

## Scope

[The user guide](../user/README.md) and its screenshot, checked line by
line against the code on `main` at `7f34bbc` (`web/src/main.rs`, the
`ui` components, `desktop` and `mobile` mains and `auth.rs`,
`design_system_dioxus`'s AccountButton and ThemePicker, `auth_sdk`'s
loopback sign-in) and against the live site, <https://cahokia.jimhillr.com>,
which the sandbox can now reach. Every web step was walked with Playwright
on a 1280x800 desktop and an iPhone 13: Getting started steps 1 to 3, the
Focus on list, No one, Escape (after a press and after a pick), the + −
Fit buttons and their keys, arrow keys after clicking the tree, Tab +
Enter on a box, the Appearance box, About, History, Explore and an
unknown address. Screenshots and `walk.json` are in the inbox folder
`audits/inbox/2026-12-23-cahokia-user-docs-cahokia/screens/`, not in the
repo.

## Findings

1. **The guide says the desktop and phone apps show the same pages; they
   don't.** They have only Home and Family Tree, linked in their top bar,
   with no ☰ sidebar, so Getting started step 2 doesn't apply there. The
   guide also names the old `pages.dev` host users don't need, says Home
   is about the ancient city (it only says "Discover your ancestors!"),
   and says nothing about what Cahokia keeps.
   [user-guide-matches-every-app](../../issues/user-guide-matches-every-app.md)
2. **A sign-in error can't be read on a phone.** AccountButton shows the
   reason only as a tooltip and a visually hidden status; the guide's
   "point at the circle to see why" needs a mouse.
   [sign-in-error-readable-on-touch](../../../design_system/issues/sign-in-error-readable-on-touch.md)
3. **No way to report a problem.** The guide says to tell "the person who
   shared Cahokia with you", but Cahokia is listed on the public jimhillr
   site, so most visitors have no such person. The shared feedback and
   help libraries (standards decision 0020) now exist.
   [report-a-problem-and-help](../../issues/report-a-problem-and-help.md)
4. **Nothing checks the guide's steps.** All of them proved scriptable;
   an eval would stop the guide drifting from the app.
   [user-guide-steps-eval](../../issues/user-guide-steps-eval.md)

## Smaller notes

- Every web step in the guide works as written, on desktop and phone:
  pressing Henry Reed says "Highlighting Henry Reed's 2 ancestors and 2
  descendants."; Escape clears it, also right after a pick from the list;
  + takes 100% to 125% and Fit (or 0) back; the arrow keys pan once the
  tree is clicked; Tab reaches Clara Reed's box and Enter focuses her.
- No console errors on any page; the Sign in avatar is visible now.
- The guide's screenshot (`family-tree.png`) still matches the app.
- "Hover over a shortened name" can't be tried: no name in the sample
  family is long enough to be shortened. The code does add the full name
  as an SVG `<title>`.
- The desktop timeout ("five minutes") matches `loopback::DEFAULT_TIMEOUT`,
  and the "close this tab" page, the phone's "Sign-in was interrupted" and
  Android's "Sign-in isn't available on Android yet" all match the code.
- The sidebar's heading is "Controls" while the guide calls it "the
  sidebar"; fine, but "Menu" would match the ☰ the guide tells people to
  press.
- The guide says "Sign in turns red"; on screen it is a red outline and a
  red wavy underline on "Sign in", close enough.

## Already tracked

- The tree reachable only from ☰ (guide step 2's workaround):
  [family-tree-hidden-behind-menu](../../web/issues/family-tree-hidden-behind-menu.md).
  Update the guide when it lands.
- Fit at 35% on a phone, names unreadable (the guide's "Press Fit"):
  [family-tree-readable-on-phones](../../ui/issues/family-tree-readable-on-phones.md).
- Explore promising tours and galleries that don't exist:
  [placeholder-pages-promise-missing-features](../../web/issues/placeholder-pages-promise-missing-features.md).
- An unknown address shows the router's raw error:
  [unknown-address-shows-router-error](../../web/issues/unknown-address-shows-router-error.md).
- The closed sidebar's controls in the Tab order:
  [sidebar-keyboard-and-screen-reader](../../ui/issues/sidebar-keyboard-and-screen-reader.md).
- A privacy page for Cahokia:
  [privacy-link-every-app](../../../design_system/issues/privacy-link-every-app.md).
- Every page titled "CahokiaCahokia":
  [page-titles-and-descriptions](../../web/issues/page-titles-and-descriptions.md).

## Not checked

- Signing in end to end (it needs a real account), so the guide's "you
  come back to the page you were on" and the signed-in menu were checked
  in code only.
- The desktop and phone apps themselves (no builds to run here); their
  steps were checked against the code.
- `jimhillr-cahokia.pages.dev`: the sandbox's network refuses it.
- Real touch gestures (drag, pinch) beyond taps.
