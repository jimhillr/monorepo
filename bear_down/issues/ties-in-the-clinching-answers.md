---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Exact clinching
order: 130
added: 2026-12-28
---

Clinched, eliminated and magic numbers count a tie as a third result of every game left ([decision 0026](../docs/decisions/0026-clinching-answers-carry-proofs.md)). The picks don't any more. Jim, 2026-12-28: "Lets just assume no ties in the future", then, for these answers, "I'd like to get the most important stuff sorted first and work back to ties later. Lets add a TODO for ties." Until this is done they stay as they are.

**Recommended rule: count a tie only in games with at least one rival**, a team that can still finish level with ours or on the other side of it for the same spot. This was tested, not proven: 124,443 random seasons, each with one game open, played through the standings code. Every time only a tie knocked a team out or let it in, the game had a rival in it. Prove it, or find the finish that breaks it, before building.

What doesn't work, all from the same runs:

- **No future ties at all.** The last game of 2021 was Chargers at Raiders, both 9-7, with the Steelers done at 9-7-1. A win for either put the Steelers in as the 7 seed. A tie put both ahead and the Steelers out.
- **Only when our team already has a tie** (Jim's first idea). A team done at 9-8 without a tie can lose its spot when two rivals at 9-7 tie each other. That came up 176 times.
- **Only games between two rivals** (Jim said yes to this one before it was tested). In 111 of the 921 finishes where only a tie knocks a team out, one of the two teams was in the other conference, so it can't be a rival. The one rival's tie makes it level with our team and changes who wins the tiebreaker.

For two teams compared alone a tie never does worse than the worse of a win and a loss. It takes a third team.

What to do:

1. Compare the published answers with and without future ties over the last weeks of the finished seasons ([clinch_truth](../clinch_truth/README.md) plays every finish both ways), and list each one that differs. Few or none may, and then the rule matters more for speed than for answers.
2. Ask Jim to pick the rule, with that list.
3. Change what goes through all three results: `OUTCOMES` in `clinch/src/rules.rs` and its users `search.rs`, `check.rs`, `certificate.rs`, `claim.rs`, `level.rs`, `margin.rs`, `strength_range.rs`, `numbers.rs`, `moves.rs`, `stake.rs`, `pair.rs`, `pair_search.rs` and `ways.rs`, the proofs in `verification.rs`, and `clinch_truth/src/every.rs` and `finish.rs`. The checker has to refuse a branch without its tie unless the rule allows it.
4. Bring the words along: decision 0026 (what a finish is, and the counts of finishes played), [0025](../docs/decisions/0025-a-scenario-for-every-magic-number.md) ("a tie is a third result", which Jim asked for on 2026-12-27) and BEAR-024 in [requirements](../docs/requirements.md).
5. If any tie is left out, the page says in a few words that it assumes no more ties. If the rule is proven, nothing is assumed and the page says nothing.
