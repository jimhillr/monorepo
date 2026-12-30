# forge decision 0024: no CI for a change of documents only

- Status: Proposed. Accepted when Jim approves the pull request that adds it.
- Date: 2026-12-30
- Deciders: Jim
- Asked by: Jim, 2026-12-30 22:56 UTC: "maybe we can just not do CI on docs
  only PRs. So we can do a ton of the planning and todo work with zero CI."
- Builds on: [decision 0023](0023-fix-main-fast-not-more-checks.md) (a check
  before merge has to earn its minutes) and "Docs don't build" in
  [mise.md](../../../standards/docs/mise.md).

## Context

A pull request of plans and to-dos builds nothing, but it still paid for three
jobs (the plan, the PR checks and `CI result`) and one more when it landed.
GitHub bills each as at least a whole minute. In the two weeks to 2026-12-30,
75 of 735 landings changed only Markdown, and 65 of those would have run
no CI under the list below. So this saves 9% of landings. The bigger
saving comes from putting several to-dos in one pull request
([how much goes in one PR](../../../standards/docs/pull-requests.md#how-much-goes-in-one-pr)),
which Jim asked for in the same message.

## Decision

1. **A change of documents only starts no CI**, on the pull request or after
   it lands. Documents are the Markdown files in `issues/` and `docs/`
   folders, and a folder's `README.md`, `AGENTS.md` and `CONTRIBUTING.md`.
2. **A document something reads still gets CI.** User guides, privacy pages,
   requirements, test fixtures, `.github/`, the root `AGENTS.md` and
   `README.md`, and each file a build or test names are left in. Any other
   file in the change brings the whole CI back.
3. **One list, checked.** The list is `paths:` in
   [pull-request-ci.yml](../../../.github/workflows/pull-request-ci.yml) and
   [push-main.yml](../../../.github/workflows/push-main.yml), and `CI_PATHS`
   in [ci_paths.rs](../../ci/gate/src/ci_paths.rs) for the merge gate. A
   [test](../../../jimhillr/workflow_tests/tests/docs_only_ci_tests.rs) fails
   when they differ, or when code compiles in or declares a document that
   isn't on it.
4. **The gate decides for itself.** When `CI result` is missing or skipped, it
   reads the change's whole file list at that exact commit. Unless every file,
   old names included, is a document on the list, it waits for CI as before. A
   check that did run and failed still blocks.
5. **Secrets are still scanned before anyone sees them.** `chores creds push`
   runs gitleaks on a change of only Markdown files and refuses to push if it
   finds a secret or can't run ([decision 0023](0023-fix-main-fast-not-more-checks.md),
   point 5).
6. **Approval doesn't change.** Whoever had to approve a document still does.

## Cost at scale

| | Now | 5x projects | 100x projects |
| --- | --- | --- | --- |
| Money a month | $0 | $0 | $0 |
| CI minutes saved | About 4 a docs-only change (estimate: 3 jobs on the PR, 1 at landing, a minute each at least), and again for each later push: roughly 500 a month | About 2,500 | About 50,000 |
| GitHub API calls added | 2 for each read of a docs-only change by the gate | Same for each change | Same for each change |

Tightest free limit: GitHub Actions minutes, 2,000 a month once the repository
is private.

## Downsides

- **The audit no longer runs on GitHub for these changes.** Spelling, links,
  issue format and decision format are checked by the git hooks on the
  author's machine. If someone skips the hooks, the mistake reaches `main`,
  where the nightly run or the next pull request with code finds it. That is
  repaired as in decision 0023.
- **The secret scan depends on the author's side.** A push that doesn't go
  through `chores creds push` isn't scanned before it lands; the weekly scan
  of the whole history still is the backstop.
- **A new reader has to be listed.** A test that opens a document at run time
  without declaring it isn't noticed by the list's test, so a change to that
  document could break the test until the nightly run.

## Options not chosen

- **Skip every `.md` file.** Recipes, guides and privacy pages are Markdown
  that ships to users.
- **Run one small job instead of three.** It still bills a minute a push, and
  Jim asked for zero.
- **Start the jobs and end them early.** GitHub bills those minutes too.
