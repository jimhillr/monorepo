# forge decision 0013: PR screenshots live in the PR's own commits

- Status: Proposed (waiting on Jim)
- Date: 2026-12-09
- Deciders: Jim
- Asked by: Jim, 2026-12-09 00:03 UTC: "Is it possible to include
  screenshots anytime we are changing user interfaces in the PR
  descriptions?"
- Related: "Screenshots" in
  [standards/docs/pull-requests.md](../../../standards/docs/pull-requests.md#screenshots),
  [`chores screenshots`](../../../chores/src/screenshots/mod.rs),
  [decision 0011](0011-stacked-pull-requests.md) (the gate squashes),
  AGENTS.md "GitHub is only a forge" and "Applications never link to
  GitHub"

## Context

[documentation.md](../../../standards/docs/documentation.md#pull-request-standards)
already asked for screenshots of UI changes, but nothing checked it and
agents had nowhere to put an image: the forges' web upload (drag an image
into the description) needs a signed-in person in a browser, and there is
no API for it. So UI PRs shipped without screenshots.

An image in a PR description has to be served from somewhere the forge
can show it, and:

1. it must never land on `main` (binaries in every clone, forever);
2. it should work the same on both forges, since a PR can open on either;
3. it should add no vendor, bucket, credential or live system (AGENTS.md:
   few vendors, free tiers, just-in-time access);
4. it is forge work only: review evidence, never something an app links to.

## Decision

1. **Every PR that changes what users see has a `## Screenshots`
   section**, before and after, at phone and desktop sizes, or `None.`
   and why nothing visible changes. PR-001 warns when a PR changes UI files
   (`is_ui_file` in [`chores/src/screenshots/ui.rs`](../../../chores/src/screenshots/ui.rs))
   without one.
2. **`chores screenshots capture`** takes them with headless Chrome's own
   `--screenshot` flag (no driver dependency), from the branch served
   locally (`mise run dev` or a prerendered page) and from the page before
   the change (the live site or a `main` build).
3. **`chores screenshots publish`** stores them in the PR's own history:
   a commit that adds the PNG files under `.pr-screenshots/`, then a commit that
   takes them back out. The branch tip's tree is unchanged, so CI, the
   hooks and the squash commit the gate lands never see them. The
   description links each image at the first commit
   (`github.com/<repo>/blob/<sha>/...?raw=true`, or GitLab's `/-/raw/`),
   which renders in public and private repos for anyone who can see the
   PR. The forge keeps the PR's commits (`refs/pull/<n>/head`,
   `refs/merge-requests/<n>/head`) after the branch is deleted, so old
   PRs keep their images.

## Options

| Option | Money | Works on both forges | Reaches main or clones | Verdict |
| --- | --- | --- | --- | --- |
| **Add-then-remove commits in the PR (chosen)** | $0 | Yes | No: only the PR's history, dropped from clones when the branch is deleted | No new vendor, credential or branch |
| Commit the PNG files on the branch | $0 | Yes | Yes: squashed into main | Ruled out by point 1 |
| A `screenshots/<branch>` data branch | $0 | Yes | Every clone while it exists; needs pruning, and agents' pushes are limited to their own branch | More moving parts for no gain |
| Forge web upload (user-attachments) | $0 | Per forge | No | Needs a person in a browser; no API |
| A public R2 bucket (`screenshots.jimhillr.com`) | $0 in the free 10 GB | Yes | No | A live system and a write credential for every agent; revisit if the forges ever stop keeping PR refs ([issue](../../issues/pr-screenshots-off-forge-hosting.md)) |

## Cost at scale

A UI PR adds about four PNG files, 50 KB to 500 KB each at 2x, to the forge's
copy of the repo, plus a few seconds of Chrome per capture.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 31 | $0 | GitHub repo size (soft 5 GB): about 20 UI PRs a day add under 300 MB a month to PR refs, outside clones | This PR; each UI PR spends a minute capturing |
| 5x | 155 | $0 | About 1.5 GB a month in PR refs; still outside clones, but GitHub may ask about size within a year ([issue](../../issues/pr-screenshots-off-forge-hosting.md)) | Same per UI PR |
| 100x | 3,100 | $0 on R2's free 10 GB if moved; forge PR refs would pass GitHub's guidance within weeks | Forge repo size: move to R2 with a lifecycle rule before 5x | A one-time move to R2 |

## Downsides

- **Repo size on the forge grows** with every UI PR, though clones of
  `main` don't. The issue above tracks moving to R2 before it matters.
- **Two extra commits per publish** in the PR's history. The gate squashes,
  so `main` gets one commit as before.
- **A force-push that rewrites the screenshots commit** can let the forge
  drop it later; publish again after a rebase.
- **The UI-file list is a heuristic**: it may miss a visible change in an
  unusual folder or flag a file that changes nothing visible (answered
  with `None.` and a reason). It only warns.
- **Capture is by hand for now**: an agent serves the app and runs
  `capture`. CI capturing every changed web app is a
  [follow-up](../../../chores/issues/pr-screenshots-in-ci.md).
