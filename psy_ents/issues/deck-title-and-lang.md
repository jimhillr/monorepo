---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

Built with the Marp CLI, both decks give an HTML page with an empty `<title>` and the build machine's locale as its language (`<html lang="POSIX">` in a cloud sandbox), so axe reports three serious violations on every story (`document-title`, `html-lang-valid`, `valid-lang`) and a screen reader or browser tab can't name the story or pick a voice. Add `title: <story title>` and `lang: en-US` to each deck's front matter (Marp's global directives), and make the deck check in [add-evals](add-evals.md) fail a deck without them. This matters the moment a deck is published as HTML ([decide-how-readers-reach-the-book](decide-how-readers-reach-the-book.md), option A). Found by [the small_products live-ux audit](../docs/audits/2026-12-19-small_products-live-ux.md).
