---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-29
---

A PR that adds a dependency to a shared crate can leave the lockfiles of the crates that use it out of date, and its own CI passes. On 2026-12-28 a new dependency in `pane/snapshot` left `chores/Cargo.lock` stale. That PR did not change `chores/`, so its CI most likely used the prebuilt `chores` (the All Licenses workflow does when the tag matches) and never read the lockfile. After it landed, every `--locked` build of `chores` failed: Tools Chores and Tools CLIs on `main`, and the license audit on every PR ([PR 2378](https://github.com/jimhillr/monorepo/pull/2378) fixed the file).

Make PR CI fail when a tracked `Cargo.lock` doesn't match its manifests: `cargo metadata --locked` for each lockfile in a project that changed, or that depends by path on one that did. Pick the lockfiles from the path dependencies in the manifests, not from a list. The error names the lockfile and the command that updates it. Check that the prebuilt `chores` tag, which hashes only `chores/`, changes when a path dependency does.

`license_rules::lockfile::stale` ([chores/license_rules](../license_rules/README.md)) already finds this without cargo or the network: on the commit before PR 2378 it names `chores/Cargo.lock` and nothing else. Our job runner runs it on `main` every day; this to-do is to run it on every pull request too, over every lockfile, because it takes well under a second.
