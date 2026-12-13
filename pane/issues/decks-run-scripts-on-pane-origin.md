---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

AR-10 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md). `standards/scripts/review-decks.sh` builds decks with Marp's `--html`, and pane serves them from its own origin under `/reviews/*` with `script-src 'unsafe-inline'` (`web/public/_headers`) in an `iframe` with no `sandbox` (`web/src/main.rs`). Agents write the decks, so a deck's script runs as pane, with Jim's Cloudflare Access session, on the origin where secrets decision 0004 puts passkey approval cards. Before mint-in-pane phase 2: build decks without `--html` (rewrite demo videos in the build), add `sandbox` to the frame and a `sandbox` directive to the `/reviews/*` CSP or serve decks from another origin, and drop `'unsafe-eval'` from pane's CSP by replacing the three `document::eval` calls with `web_sys`. Update `docs/threat.toml`. $0.
