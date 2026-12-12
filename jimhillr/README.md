# jimhillr

[![Eval coverage](https://raw.githubusercontent.com/jimhillr/monorepo/evals-results/badges/monorepo.svg)](https://github.com/jimhillr/monorepo/blob/evals-results/verdicts.json)

Code about the repository itself rather than any one project, and the
public jimhillr site, [www](www/README.md). The Cargo workspace holds [model](model/README.md), the dev plane's shared types, and
[workflow_tests](workflow_tests/README.md), which checks the GitHub
Actions workflows in `.github/workflows/`. How to build
and test it is in [CONTRIBUTING.md](CONTRIBUTING.md).

## Projects

### model

The dev plane's shared vocabulary (planes, kinds, domains, review domains, projects, decisions) as Rust types, and the generated [concepts page](docs/concepts.md). See [model/README.md](model/README.md).

### workflow_tests

Tests for GitHub Actions workflows in this repository. See [workflow_tests/README.md](workflow_tests/README.md) for details.

### www

The public jimhillr site, <https://www.jimhillr.com>: every product, its stage and what's next. Its own crate, not a workspace member, prerendered into static files that the edge Worker [www_worker](www_worker/README.md) serves, with unreleased parts behind edge flags. See [www/README.md](www/README.md). The user guide is [docs/user/README.md](docs/user/README.md).

## Structure

This workspace follows the standard Cargo workspace pattern with:
- Top-level `Cargo.toml` defining the workspace
- Member projects in subdirectories
- Shared dependencies defined in `[workspace.dependencies]`
