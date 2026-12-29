---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "License audit / Phase 2: notices in shipped apps"
order: 20
added: 2026-12-09
---

Phase 2 of the license audit ([standards/docs/licenses.md](../docs/licenses.md)). Phase 1 checks every dependency and font against `standards/licenses.toml` and `chores licenses --notices <project>` lists what each project owes, but no deployed app ships those notices yet. A package Jim approved outside the policy can't be shipped at all (LIC-007, 2026-12-29), so this is about the licenses the policy allows, such as MIT and BSD. Do: (1) have the shared build tasks (`standards/tasks/`) write each deployed app's third-party notices page from `chores licenses --notices`, with the license texts and every Apache-2.0 NOTICE file (read from the crate sources `cargo metadata` downloads) and the font OFL texts, served on the app's own origin (never a link to GitHub) and linked from its footer or about page; (2) add a LIC rule and a check in the deploy job that the live app serves it; (3) check the licenses of the CI tools pinned in `mise.toml` files and the GitHub Actions the workflows use (they aren't shipped, so only LIC-001 applies). Done: every app on `<name>.jimhillr.com` serves its notices, the check fails a deploy without them, and the docs say so.
