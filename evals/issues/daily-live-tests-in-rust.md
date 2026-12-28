---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 5
added: 2026-12-28
---

Run each site's Rust live tests (`tests/live.rs`, first `jimhillr/www`) every day from the job runner, and store what they find as `observe` results.

A deploy runs them now (`LIVE_TESTS_DIR`), but the daily check only repeats `http` and `rule` evals. A production result counts for two days (`fresh_days`), so seven of jimhillr's ten requirements, five of them musts, stop being met two days after each deploy: JIMH-001 to 005, 007 and 010. The first time is about 2026-12-30 23:17 UTC. Until this is done, a redeploy of `jimhillr/www_worker` renews them.

- **Running them:** the Container has no Rust toolchain. Build the test program in a stage of `operate/job_runner/container/Dockerfile`, as the `evals` command is, and run it with `--ignored` and `BASE_URL`. The tests read this checkout's project files, so they must find the daily checkout, not the path they were built in.
- **Reading them:** let `evals observe` read the test log for `cargo` evals of stage `cd`, as `evals run` does after a deploy. A test the log doesn't name is a failure, never a pass.
- **Redeploying:** the image must rebuild when a live test changes (`affected-by` in the job runner's `mise.toml`), or the daily run checks old promises.

Done when a JIMH requirement with only `cargo` live evals is still met three days after a deploy. Other sites whose promises a plain request can't check, such as me and sponsor, can then use the same way.
