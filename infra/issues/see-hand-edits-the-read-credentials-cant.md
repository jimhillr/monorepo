---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Plans read `github` and `auth0` with narrow credentials that every pull request can use. Three kinds of setting are left out of the answers they get, so a hand edit of them in a dashboard shows in no plan (`infra/plan_rules/src/hidden.rs`): a ruleset's bypass list, the repository's merge settings, and an Auth0 connection's options (password policy, brute-force protection, passkeys). A ruleset edit is caught by its edit time; the other two aren't, until the next apply of that stack sets them back. Giving the read credentials more access is the wrong fix: seeing merge settings needs a write token, and `read:connections_options` also shows a social connection's client secret. Instead, compare them where the stronger credentials already are: after each `apply credentials` job, and in a scheduled Rust check that runs without a pull request's code, and light a pane light when one differs from the code. Decide with Jim where that check's credential lives, since `infra-credentials` waits for him on every run.
