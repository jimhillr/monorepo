- Actor: blueeel
- Audit: user-docs
- Target: sparkhill

# Blue Eel: the user guide against the app

The blueeel actor's charter is to keep Blue Eel, the top-priority product,
working for children and parents on every device, analytics-free. This
audit read sparkhill's user guide ([README](../user/README.md),
[Using Blue Eel](../user/blue-eel.md) and
[Using the Spark Hill website](../user/website.md)) line by line against
the code on `main` (`c1c737f`, 2026-12-05) that each line describes.

## Since last look

The same. This actor's 2026-11-29 runs (a `live-ux` walk of sparkhill and
a `requirements-reality` audit of the `blueeel` placeholder) filed 19
issues; 16 are still open, among them every Blue Eel layout and
accessibility fix (`blue-eel-fit-practice-to-screen`,
`blue-eel-canvas-resize`, `blue-eel-button-contrast`,
`blue-eel-keyboard-menus`, `blue-eel-page-titles-headings`), and the
`webapp/` code hasn't changed since. Three are done. The guide itself is
well written and mostly right; what it gets wrong is the returning
learner, the case a family meets on day two.

## Scope

- Every step, button name and message in the three guide pages, checked
  against `webapp/src/main.rs`, `pages/*.rs`, `components/practice.rs`,
  `components/settings_panel.rs`, `state.rs`, `settings.rs`,
  `progress.rs`, `technique.rs`, `webapp/index.html`, and the website's
  `src/templates/index.rs` and `src/error_views.rs`.
- The addresses in the guide against `webapp_cloudflare/mise.toml` and
  `cloudflare/mise.toml` (`DEPLOY_URL`): both still current.
- Right as written: Begin, Start, I'm Ready to Try, ✓, "Begin!", "Great
  job!", "Try again!", three misses then "Let's try another one.", the
  Tracing, Pattern and Freeform round, Go, the congratulations page and
  Start Over, ☰ and ⋮, Student, Sequence (commas or spaces), Technique,
  Save, Escape or a press outside to close, "Standard" for no name,
  `?practice=` and `&tech=`, no pinch-zoom (`user-scalable=no`), the
  install manifest, the 404 page and Go back, the website's four
  sections, its anchors and every Contact Us link.

## Findings

1. **A returning learner who presses Begin starts the letters again.**
   Begin always opens `/letter`, and a finished level's progress is never
   restored, so a learner on words or capitals who comes back and presses
   Begin, as the guide says, is back at b with Tracing. The same happens
   after finishing a level and closing the page before Go. The guide
   promises "carries on where that learner left off". Issue:
   `blue-eel-begin-opens-current-level` (done: `blue_eel/src/place.rs`).
2. **One technique for the whole tablet.** The technique is saved per
   device, and Go overwrites it on each round. On a tablet shared by
   several learners, which the guide invites, learner B gets the round
   learner A reached, and a teacher's choice in Settings is replaced
   without a word. Issue:
   `blue-eel-technique-per-learner` (done: `blue_eel/src/place.rs`).
3. **Edges the guide doesn't mention.** A Sequence covers only the levels
   it names, so the rest run the whole course; Pattern or Freeform chosen
   in Settings shortens the round; a `?practice=` session goes on to the
   whole next level and saves it, against "never changes the learner's
   saved progress"; and a single-letter practice says "Let's try another
   one." and shows the same letter. Issue:
   `blue-eel-guide-course-edges` (done: the guide says each one, and a
   single letter now says "Let's watch it again.").

## Smaller notes

- The website's footer link **Blue Eel** goes to the original
  blue.eel.education, and the site never links to our own free copy, so
  a family reading about Spark Hill can't find it there. The guide says
  so honestly; whether the site should link to it is Jim's call.
- The website's 404 page has its own **Go to the home page** and
  **Contact Us** links; the guide's "press **Spark Hill**" is about the
  header, which that page may not show. Worth one line in
  [Using the Spark Hill website](../user/website.md#getting-help).
- The menu footer says "© 2020", copied from the original app.
- The word level is three words (`hi`, `have`, `fun`); the guide doesn't
  promise more, which is right.
- blueeel's own guide (`blueeel/docs/user/README.md`, since removed) still
  describes a welcome page that runs only on a developer's computer and
  points readers here, which is right while
  `blueeel/issues/decide-blueeel-future.md` is open.

## Already tracked

- Layout, canvas and accessibility faults a guide reader would hit:
  `blue-eel-fit-practice-to-screen`, `blue-eel-canvas-resize`,
  `blue-eel-words-fit-the-canvas`, `blue-eel-keyboard-menus`,
  `blue-eel-button-contrast`.
- The feedback path the guide says is missing:
  `user-feedback-phase-6-blue-eel`.
- The move to a `jimhillr.com` address, which changes every URL in the
  guide: `jimhillr-com-phase-4-move-to-subdomain`.
- The website's section jump that "sometimes misses":
  `website-guide-section-jump-is-fixed`.

## Not checked

- The live sites: `*.pages.dev` was blocked by this sandbox's network
  policy. Finding 1 was found by reading `practice.rs`, `progress.rs` and
  `home.rs`, not by walking it; the Playwright test the issue asks for
  is the proof.
- Whether `blue-eel-settings-phone.png` still matches the panel: the app
  wasn't built here (it needs the Dioxus 0.6 CLI).
- The guide on a real tablet with a stylus.
