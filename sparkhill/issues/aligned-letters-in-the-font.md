---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-08
---

The `font` mode draws Blue Eel's text in a font made from each letter set
(`blue_eel/public/assets/fonts/blue-eel-letters-*.ttf`), but the `aligned`
letters mode (PR 1299) only moves the letters a learner traces: text in
the font still uses each set's letters as drawn. Build an aligned font for
each lettering version (or one per version with `aligned` on) with
`UPDATE_LETTERS_FONT=1`, pick it in `modes::letters_font_family` when both
modes are on, and add a scorecard column for the aligned letters so the
experts see whether snapping to the lines changes how tracings score.
