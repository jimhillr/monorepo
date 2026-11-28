# Phase 0: prototype `chores forge render`

- Epic: forge
- Phase: 0
- Priority: high

One CI definition renders `.github/workflows/*.yml`, `.gitlab-ci.yml` and Forgejo or Diffinery workflows. Each one calls only `mise run ci` and `chores` commands. Add a drift check that fails if a generated file is hand-edited (conformance case 11).

Work is kept as a patch in project files until a git host accepts merges.
