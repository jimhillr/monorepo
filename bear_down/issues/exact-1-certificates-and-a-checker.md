---
kind: todo
priority: priority
tags: [agent-generated]
epic: Exact clinching
order: 10
added: 2026-12-26
---

Points 5 and 6 of [decision 0026](../docs/decisions/0026-clinching-answers-carry-proofs.md). Move `cli/src/clinch/`'s search into a small crate, `bear_down/clinch`, that depends only on `bear_down/core`, and change no answer. Make the search write a certificate for every fact it states today (clinched, out of reach, wins needed, each magic number): a finish for a claim about some finish, a tree of splits with records and settled leaves for a claim about every finish. Put the lemmas before any branch (point 4): the team's own games take one step each by Lemma 5, apart teams and games that can't matter are set aside by Lemma 1 and Theorem A, and a split is made only on a game no rule settles. Every step in a certificate names its lemma, and the checker tests that lemma's condition. Report the splits a question needs, before and after. Add the checker, with no search in it, and run it in the site build and the odds computation: a fact whose certificate fails is dropped and the build reports it. Prove the checker's bounds and its refusal of a tree with a missing branch with Kani (`src/verification.rs`, FV-004), list the crate in `docs/verification.toml`, and show each proof fails when the code is broken on purpose. Report how many facts were verified, the certificates' sizes and the build time before and after. Not in `bear_down/core`.
