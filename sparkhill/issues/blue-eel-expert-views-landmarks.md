---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

Fix the landmarks and headings of Blue Eel's signed-in and expert views, and put them under the axe test. axe-core 4.14 on every expert view (`/experts`, `/shared-learners`, `/tracings`, `/feedback`, `/lettering`, `/contact-sheets`, `/setup-links`, `/practice-lab`) finds a `main.manage-main` (`src/experts.rs`, `src/experts/views.rs`) inside the app's own `main.app-main` (`src/main.rs`): two main landmarks, one nested. Make the inner one a `div` or `section`. `/tracings` has only an `h2` (`src/experts/tracings/view.rs`), and `/shared-learners` has no heading while loading or after an error (`src/experts/learners/view.rs` renders the `h1` only in `LearnersList`); its `h1` says Learners where the left bar says Learners shared with me. Practice settings jumps from `h1` to `h3` (the share panel) and Privacy from `h2` to `h4`. `e2e/axe.spec.ts` covers only the learner screens, so none of this is caught: add sign-in, session, learners, sharing and the expert views signed in with `e2e/expert.ts`'s mock. [report](../docs/audits/2026-12-19-blueeel-live-ux.md)
