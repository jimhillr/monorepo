---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-24
---

Delete what people send with Blue Eel's **Send feedback** 2 years after they sent it, and say so (Jim, 2026-12-24: "We should change our feedback policy to be 2 years"; [PRIV-307](../../standards/docs/privacy-promises.md)). Today Blue Eel's `feedback` table is never swept, and its privacy page gives no time. Bear Down already deletes its own ([bear_down/live/src/fans.rs](../../bear_down/live/src/fans.rs)).

Move that sweep into `feedback_worker` beside `sweep_support`: the 2-year constant, the page at a time, the stop at a share of the day's writes, and an optional earlier limit for what was sent under a product's older promise, which Bear Down passes in (90 days for what was sent before 2026-12-28). Call it from Blue Eel's daily run ([sparkhill/blue_eel_manage_worker/src/lib.rs](../../sparkhill/blue_eel_manage_worker/src/lib.rs), after `sweep_support`). Then add "kept about 2 years, then deleted" to Blue Eel's privacy page (`sparkhill/blue_eel/src/pages/privacy.rs`), its [user guide](../../sparkhill/docs/user/blue-eel.md) and its risk model, and set PRIV-307's state to met. Blue Eel needs no shorter time for children's data: the form is for grown-ups, has no id, asks people not to write a learner's name, and the app never adds one; keep it that way (SPRK-011).

Support requests (**Ask for help**) keep their own rule, deleted 12 months after they close, and so do the experts' notes, which belong to an account.
