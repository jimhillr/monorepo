---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-25
---

Point 5 of [decision 0024](../docs/decisions/0024-rules-first-then-ratings-then-odds.md): Jim chose "Words first, numbers one tap away" (2026-12-25). On Picks, put the games that count toward a magic number first, then the rest by swing; let the rules win where the odds take the other side; say each card's pick, its reason and the favorite in words, with the numbers under **Why it matters**; and fold the odds at the top into one closed line, "Our estimates". The app (`web/src/main.rs`) and the prerendered page (`cli/src/prerender.rs`) change together. Update BEAR-002 and BEAR-007 in the [requirements](../docs/requirements.md), which ask for the percentages, with their evals.
