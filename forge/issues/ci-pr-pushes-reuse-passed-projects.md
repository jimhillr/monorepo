---
kind: todo
priority: priority
tags: [agent-generated]
epic: CI minutes
added: 2026-12-24
---

On a new push to a pull request, skip the projects that already passed on an earlier push with the same inputs. This is the part of [reuse by inputs](ci-results-phase-5-reuse-by-inputs.md) that needs no results API, so it can start now: `chores main-deploy` ([source](../../chores/src/main_deploy.rs)) already makes the same decision after a landing, from GitHub's check runs and `affected.sh --files`. Add the same decision to the `plan` job of [mise-projects.yml](../../.github/workflows/mise-projects.yml) for pull requests: a project is skipped when `ci / ci (<project>)` passed on an earlier head of this PR and nothing it depends on differs between the two merge results, main's moves included. Take only check runs made by GitHub Actions, run everything when anything can't be read, and never skip when the PR changes CI's own definition.

Two things break if it is done carelessly. `main-deploy` looks for passed checks on the landed head only, so it must also accept the earlier head that was reused, or main runs those projects again and the saving moves instead of landing. `CI result` must still fail when a project has neither run nor been reused. Nightly CI keeps running everything.

Expected saving: part of the 58% of sampled PR jobs that repeated an earlier push of the same branch (numbers in the reuse to-do). 15% of Pull Request CI's minutes brings it under its 90,000 budget. Done when a second push that touches one project runs only that project and what depends on it, and the daily CI minutes check passes that line for a week.
