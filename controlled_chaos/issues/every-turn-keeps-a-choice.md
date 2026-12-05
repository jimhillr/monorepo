---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Keep a real choice in every turn. Each player starts with three cards, draws one a turn and spends two (an attack and a defence), so the hand is empty by round 4 and from then on every move is forced: draw one card, play it, and lose every defence ([live-ux audit](../docs/audits/2026-11-29-controlled_chaos-live-ux.md), desktop-k6.png, "Player 1's hand: (empty)" from round 7). A whole game took about 50 seconds of pressing Space. The rulebook's second draw, from the society pile (rulebook.md line 51), would keep hands full but isn't built. Propose a hand rule in official_rules.md (for example draw up to a hand of three, or the society draw from `rules-crisis-and-society-cards.md`) in a PR labelled `needs-human` for Jim, then build it in `src/rules.rs` with CHAOS-002 evals.
