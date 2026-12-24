---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

COOK-007 promises recipes that "span breakfast, lunch, dinner and dessert across many cuisines", and `cookbook/README.md` says the same, but all 365 recipes in `content/` are tagged `dinner` (counted 2026-12-23) because the weekly menu is a dinner a day. Either the requirement and README change to "a different dinner every day, across many cuisines" (Jim's review on the PR, since it changes a promise) or the content needs other meals. Recommend the first. Its only content eval, the `recipes-read-as-real` judge, has never run (eval engine phase 7), so COOK-007 stays `unknown` either way; once the text is settled, add a `ci` cargo eval that counts cuisines and checks every recipe has a meal tag, so the verdict has something real to read. See the [requirements-reality audit](../docs/audits/2026-12-23-cookbook-requirements-reality.md).
