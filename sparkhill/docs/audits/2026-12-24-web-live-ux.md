- Actor: web
- Audit: live-ux
- Target: sparkhill

# Blue Eel for everyone: keyboard, screen reader, zoom and touch (2026-12-24)

Charter: "Keep every site found, readable by agents and fast." Rules read:
[web.md](../../../standards/docs/web.md) (WEB-204). This run looked only at
the accessibility part of `live-ux`, at phone and tablet sizes. The
roster has no accessibility actor; this one's audit covers it and it had
never looked at Blue Eel.

## Since last look

First look by this actor. The accessibility findings of the blueeel actor's
[live-ux run of 2026-12-19](2026-12-19-blueeel-live-ux.md) hold as fixed
on the pages open to a visitor: Skip to content is the first stop, buttons
and fields are 44 px or more, and headings are in order. The problems below
come from using the app rather than scanning it.

## Scope

- Blue Eel live at `f1f3535` (deployed 2026-12-24 13:39 UTC), the head of
  `main`. The Spark Hill website was not visited.
- 19 addresses, signed out: home, the three practice levels,
  congratulations, Practice settings, the grown-ups' and Start here pages
  as a visitor sees them, Help, Privacy, Money and an unknown address. At
  390 and 320 px, on an 820 px tablet and on that tablet at 200% zoom, with
  reduced motion on: axe (WCAG 2.0 to 2.2 A and AA, best practice),
  sideways scroll, cut-off text, control sizes, running animations.
- Seven of them again with the text size doubled, phone and tablet.
- By keyboard: Tab through eight pages, then home to a letter, Start, Ready,
  Hide dots and Done, the menu, the who-is-using chip, Help's search, Save
  and Forget. The accessibility tree of the main pages read by hand.
- Chromium only. Each file was fetched once and reused; anything but a
  read was stopped in the browser. No sign-in, no form sent.

## Findings

1. **The result of a tracing is never spoken,** and Start and I'm Ready to
   Try each send the keyboard back to the top of the page.
   [blue-eel-practice-says-the-result](../../issues/blue-eel-practice-says-the-result.md)
2. **Nobody can zoom, on any page.** It is on purpose, for tracing, but it
   also covers Help and Privacy, and the writing area already guards itself.
   The to-do allows zoom everywhere else. It rewords SPRK-007, which Jim
   hasn't confirmed, so its PR asks him.
   [blue-eel-pinch-zoom-off-the-writing-area](../../issues/blue-eel-pinch-zoom-off-the-writing-area.md)
3. **Opening a page says nothing** to a screen reader and loses the
   keyboard's place.
   [blue-eel-new-page-takes-focus](../../issues/blue-eel-new-page-takes-focus.md)
4. **With text doubled, the header's Guest chip spills out** and the
   account table makes the page scroll sideways.
   Fixed the same day by [pull request 2166](https://github.com/jimhillr/monorepo/pull/2166).
5. **The Guest chip's menu won't close** with Escape or a tap elsewhere.
   Fixed the same day by [pull request 2166](https://github.com/jimhillr/monorepo/pull/2166).

## Smaller notes

- The letter still draws itself with reduced motion on. That is the lesson,
  not decoration, so it isn't a finding.
- What an account adds has two regions with the same name (axe
  `landmark-unique`, moderate).
- Tracing itself needs a pointer. WCAG 2.1.1 excepts input that depends on
  the path of a movement, so this isn't a failure.
- The blue name in the header is 27 px tall.

What works well: apart from the zoom rule, axe finds nothing serious on any
page; no page scrolls sideways at any size, including 200% zoom; the menu
traps focus and gives it back to its button; Forget asks first, with focus
on the safe answer; Help's search says when nothing matches.

## Already tracked

- "Try again!" not saying what was wrong:
  [tracing-feedback-says-what-to-fix](../../issues/tracing-feedback-says-what-to-fix.md).
- What to do on the first try: open PR 2155. Open pull requests 2128, 2132,
  2140 and 2154 don't fix a finding here either.

## Not checked

- A real screen reader, a real phone or tablet, Safari and Firefox, and a
  real pinch.
- Every signed-in page: this run didn't sign in.
- What a right tracing shows: only a wrong one was tried. It uses the same
  line of the card in the code.
- The design system look, which is off by default.
