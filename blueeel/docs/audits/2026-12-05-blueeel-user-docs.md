# blueeel: user guide against the app

- Actor: blueeel
- Audit: user-docs
- Target: blueeel
- Date: 2026-12-05
- Commit: `c1c737f` (`main`)

Charter: keep Blue Eel, the top-priority product, working for children
and parents on every device, analytics-free. Rules read:
[product-lifecycle.md](../../../standards/docs/product-lifecycle.md),
[web.md](../../../standards/docs/web.md),
[evals.md](../../../standards/docs/evals.md) and "User docs" in
[documentation.md](../../../standards/docs/documentation.md#user-docs).

## Since last look

Same. This actor's
[requirements-reality audit](2026-11-29-blueeel-requirements-reality.md)
of 2026-11-29 filed four issues (the project's future, its tests, an
honest page and README, small screens). None has been worked and
`src/main.rs` is unchanged. Earlier today the actor audited the guide of
the live Blue Eel app in `sparkhill`; this run covers the `blueeel` stub's
own guide, which had never been walked.

## Scope

The whole [user guide](../user/README.md), followed step by step on
Ubuntu in a cloud sandbox:

- Getting started: mise itself couldn't be installed here (its site is
  blocked by the sandbox's network policy), so its two steps were run by
  hand with what `mise.toml` installs: the `wasm32-unknown-unknown`
  target, `cargo install dioxus-cli@^0.6 --locked` (0.6.3, about nine
  minutes from source), then the `dev` task's own command,
  `dx serve --platform web --port 8080`. The page was up on
  `localhost:8080` within a minute of starting.
- "How to find your way around the page" and "How to find reading support
  now", walked in Playwright at 1280 and 390 px wide
  (`screens/*-home.png` in the inbox folder): every heading, button,
  card and link the guide names is there with the words it gives; About
  and Lessons scroll to their sections; a lesson card does nothing; both
  footer links open in a new tab. No console errors.
- Getting help, against the steps above, and the README, CONTRIBUTING.md
  and every issue file in `blueeel/issues/`.

## Findings

1. **The tab says "dioxus | ⛺" (fix).** With no `Dioxus.toml`, `dx
   serve` uses its default title, so the guide's reader sees "dioxus" in
   the tab, bookmarks and history, not Blue Eel. cookbook and cahokia set
   theirs in `Dioxus.toml`.
   [page-title](../../issues/page-title.md)

## Smaller notes

- The guide is otherwise true to the page, word for word, and honest that
  the lesson cards do nothing and nothing is published. Its pointer to the
  live Blue Eel in `sparkhill` is the most useful line in it.
- Getting help's "The page doesn't load" item covers a slow first build,
  but the slow step is `mise install` compiling the Dioxus CLI (about
  nine minutes here when no prebuilt binary is found); the first
  `dx serve` build took under a minute. Worth one line if the stub is
  kept.
- The footer's "© 2024 Blue Eel Education. All Rights Reserved." isn't in
  the guide, rightly, since it is tracked for removal below.
- [write-requirements](../../issues/write-requirements.md) (2026-11-28)
  and [draft-blueeel-requirements](../../issues/draft-blueeel-requirements.md)
  (2026-11-29) ask for the same `docs/requirements.md`.

## Already tracked

- The guide is written for learners and parents, but only a developer can
  follow Getting started, because the stub is published nowhere; whether it
  ever will be is Jim's call:
  [decide-blueeel-future](../../issues/decide-blueeel-future.md).
- The page and README promise lessons that don't exist, the 2024
  copyright line, and CONTRIBUTING.md's `dx` 0.7.2 against `mise.toml`'s
  0.6: [honest-page-and-readme](../../issues/honest-page-and-readme.md).
- Layout on small phones: [small-screen-layout](../../issues/small-screen-layout.md).
- Tests that read source text instead of the page:
  [render-tests-not-source-greps](../../issues/render-tests-not-source-greps.md).

## Not checked

- `mise install` and `mise run dev` themselves: mise can't be installed
  in this sandbox, so the steps ran as the commands those tasks wrap.
- The two outside sites (dyslexiaida.org, chadd.org): blocked by the
  sandbox's network policy; the links were checked only as rendered
  (`href`, `target="_blank"`).
