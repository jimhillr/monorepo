# forge decision 0010: auto-approve generated changes by what they touch

- Status: Proposed (waiting on Jim)
- Date: 2026-12-07
- Deciders: Jim
- Asked by: Jim, 2026-12-07 02:54 UTC: "Pane can likely just have
  everything stored in the repo ... Lets try very hard not to have a
  database for any features", then 02:55 UTC: "To make that super robust we
  need efficient auto-approvals for specific kinds of commits and a way to
  flag those commits. For example pane will need a way to make commits that
  are guaranteed to be safely auto-approved because it's generated code
  from well known code paths."
- Related: [decision 0005](0005-machine-identities.md),
  [decision 0008](0008-reviewer-runner-and-private-github.md),
  [decision 0009](0009-private-github.md),
  [standards decision 0014](../../../standards/docs/decisions/0014-faster-pr-approvals.md),
  [reviewer Worker](../../reviewer/README.md),
  [shared check](../../ci/gate/src/generated.rs)

## Context

If pane and other services keep their data as files in the repo instead
of a database, every write is a pull request that has to land on `main`
through the gate. Today the reviewer Worker auto-approves only
product-plane agent PRs and safe Dependabot bumps, so a pane write (pane
is in the dev plane) would wait for Jim. A label or a "trust me" line
can't make that safe: anyone who can open a PR can add one.

## Decision

1. **Safe by what the diff touches, not by who sent it.** A generated
   change is approved only when every file it touches, renames' old names
   included, is a data file (`.toml`, `.json`, `.jsonl` or `.csv`) under
   a glob its generator declared, within the generator's file and line
   caps, and only in the plain `change` domain (never `docs`, `cost`,
   `risk`, `minting` or any other). Such a change can't touch code, so the
   CI that runs on it is main's own build, tests and validators.
2. **Declared on main, Jim-only.** Each generator is a
   `[generators.<name>]` entry in
   [`standards/reviewers.toml`](../../../standards/reviewers.toml):
   its own GitHub App login (`NAME[bot]`), its path globs and caps. The
   reviewer and the gate read the file from `main`, never from the
   change, and a change to it is in the `minting` domain, so only Jim can
   add or widen a generator. The code refuses any glob outside one named
   project folder, under `standards`, `forge`, `infra`, `tofu_state`,
   `secrets`, `risk`, `threat`, `auth_sdk`, `deploy` or `issues`, under a
   `docs/` folder, on a build, deploy or policy file name, or without a
   data file type, and fails the whole generator closed if any of its
   globs breaks a rule.
3. **The flag is routing, not proof.** A generated change comes from its
   generator's App, on a `generated/<name>/...` branch in this repository
   (no forks), with a `Generated-by: <name>` line in its description. The
   reviewer also requires every commit to be by the generator's login, as
   a second factor. Agent, reviewer and gate accounts and Dependabot can
   never be generators.
4. **One shared check.** [`ci_gate::generated::check`](../../ci/gate/src/generated.rs)
   holds the rules; the reviewer Worker approves with rule
   `generated-data`, and the gate's `auto_review_eligible` counts that
   approval only when the same check passes, like the Dependabot rule.
   It needs green `CI result` but no `## Attention` or `PR summary`: the
   generator writes a fixed description and the diff is data.
5. **Red flags stay Jim's.** A blocking label (`needs-human`, `cost`,
   `credential-change`, `security`, `human-review`), an outstanding
   change request, a draft or a conflict stops it, as for every rule.
   Credentials and secrets are never data a generator writes.
6. **Content is checked by CI from main.** Each generator's data has a
   Rust schema in the project that owns it, and that project's CI parses
   every file under its data paths, for every PR (agents' included). Where
   a file is derived from other repo files, CI regenerates it and fails on
   any difference.
7. **Dormant until the first generator.** This PR ships the rule with no
   generator declared, so nothing changes until Jim approves an entry, its
   App exists and its schema check is in CI (the follow-up issue files).

## Options

| Option | Money a month now | Verdict |
| --- | --- | --- |
| A. Declared generators, path- and type-checked diff, CI validates content (chosen) | $0 | Safe even if the generator's key leaks: the worst it can land unreviewed is valid data in its own paths |
| B. A label or description flag alone | $0 | Anyone who can open a PR can add it |
| C. Generator identity alone (trust the App) | $0 | A leaked key or bug could land code |
| D. Keep a database for pane | $0 on D1 Free | Against Jim's 02:54 UTC rule; data out of agents' sight |
| E. Write data to an unmerged branch (like `claims`) | $0 | Fine for short-lived claims; data that must be on `main` still needs this |

## Cost at scale

One extra GitHub API call per generated PR (its commits), inside the
reviewer's existing Workers Free budget. Each generated PR costs one CI
run of the project that owns the data.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 31 | $0 | MR budget (`chores mr-budget`) and gate writes, 20 an hour; about 10 to 50 generated PRs a day fits | This PR, then about 4 small PRs for the first generator |
| 5x | 155 | $0 | Gate writes and CI runs: batch writes, one PR per generator per few minutes | About 1 PR per new generator |
| 100x | 3,100 | $0 on Workers Free if batched; Workers Paid $5 if not | Gate landing rate (one at a time): generators must batch, or move to per-project data branches | About 1 PR per new generator, plus batching work |

## Downsides

- Each write still takes a CI run and a gate landing, minutes not
  milliseconds, so generators must batch and pane must show "saving" until
  its change lands. Claims stay on their data branch.
- Each generator is another GitHub App with a write key; a leaked key can
  open PRs anywhere, though only its declared data can land without Jim.
- GitLab has no equivalent yet: generated changes go to GitHub only until
  the gate's GitLab side gets the same check.
- Data in the repo is public while the repository is; nothing private or
  personal can be generator data until decision 0009 makes it private.
