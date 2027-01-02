# What a deploy spends its minutes on (measured 2026-12-30)

Step 4 of [deploys-2](../../issues/deploys-2-keep-the-checked-bundle.md):
measure before building anything. The question was how many minutes a release
build would add to pull request checks, and how often what lands matches what
was checked.

**Answer: building the bundle in pull request checks would cost about 1.9
times the build minutes it replaces, and 36% of deploys would still have to
build after landing.** So build once, after landing, in a job with no secret,
and let our side do the upload.

## What was read

Job and step times through `chores creds runs --run <id>`:

- the newest 50 Push Main runs, 2026-12-29 05:58 to 2026-12-30 13:44 UTC:
  92 project jobs, 83 of which built and deployed (9 stepped aside for a
  newer commit);
- 63 Pull Request CI runs since 2026-12-25 on 24 branches that still exist:
  274 jobs of projects that deploy.

One and a half days, heavy on Blue Eel, Bear Down and the job runner. Read the
shares, not the last digit.

## Where the project jobs' minutes go on `main`

| Part | Minutes | Share of 787 |
| --- | ---: | ---: |
| `mise run release` (compile) | 364 | 46% |
| `mise run deploy` in `bear_down/cloudflare` (its data) | 216 | 27% |
| `mise run deploy` everywhere else (the upload) | 23 | 3% |
| `mise run ci` again, no accepted pass | 34 | 4% |
| Set-up, live checks, evals, caches | 150 | 19% |

Five projects are about 345 of the 364 compile minutes:

| Project | Deploys | Release, average | Deploy step, average | Pull request pass accepted |
| --- | ---: | ---: | ---: | ---: |
| `sparkhill/blue_eel_manage_worker` | 14 | 444 s | 12 s | 8 |
| `operate/job_runner` | 11 | 516 s | 38 s | 5 |
| `bear_down/cloudflare` | 12 | 265 s | 1,082 s | 10 |
| `pane/cloudflare` | 8 | 365 s | 11 s | 6 |
| `bear_down/live` | 10 | 273 s | 33 s | 4 |
| The other ten | 28 | 40 s | 13 s | 20 |
| **All** | **83** | **263 s** | **173 s** | **53 (64%)** |

"Accepted" is today's rule (`chores main-deploy`): nothing the project depends
on differs between what the pull request tested and what landed, and the pass
is under 24 hours old. A bundle matched by hash alone would have no age limit,
so it could match somewhat more often. The answer doesn't hang on it (below).

## Build in the pull request, or after landing

A project that deploys was checked 1.52 times per pull request (274 jobs for
180 pairs of pull request and project), and its `ci` doesn't make the release
bundle today, so nearly all of the build would be extra.

| Way | Compile minutes for these 50 landings |
| --- | ---: |
| Today, and **build once after landing** | 364 |
| Build in the checks, build again on no match | about 553 + 131 = 684 |
| The same, if every deploy matched | about 553 |

Even a perfect match rate loses. What the pull request way buys is a shorter
wait: about 4 minutes off the 64% of deploys that match.

It also needs the build after landing anyway, for every deploy with no match,
and it lets files a pull request built go live, which
[push-main-p90](../../issues/push-main-p90-under-budget.md) rules out ("reuse
only what `main` built").

What keeps the repository public is not the compile but the token: deploy
environments and their secrets are public-only on GitHub Free. A job that only
compiles needs neither.

## Bear Down's deploy is mostly not a deploy

`deploy:data` runs the simulator and writes past weeks, weeks to come, threats
and pages with the Cloudflare token set. It took 212 to 366 seconds in five
runs and 1,104 to 2,058 in the other seven. No kept bundle shortens that, and
"upload a bundle" doesn't describe it.
[Retiring the simulator](../../../bear_down/issues/verifiable-4-retire-the-simulator.md)
and the `*-between-deploys` to-dos take it out; until then its data has to be
made before the hand-over, in a step with no deploy token.

## Why the compile is slow

Read from `mise-projects.yml`, and tested a day later
([below](#what-a-warm-build-folder-saves-measured-2026-12-31)): a deploy job caches only its
own folder's `target/`, while the big releases compile in another one.
`blue_eel_manage_worker` builds `../blue_eel` and `../blue_eel_bevy`,
`pane/cloudflare` builds `../web`, `bear_down/cloudflare` builds the
`bear_down` workspace, and the job runner builds inside Docker. Those start
cold each time. The to-do is
[push-main-p90](../../issues/push-main-p90-under-budget.md).

## Cost at scale

Compile minutes a month at this sample's rate (about 38 landings a day). $0 on
GitHub while the repository is public. The Containers column is 4 vCPU and 12
GiB at the [plan's](../plans/2026-12-private-github.md) prices, about $0.0066
a minute, for when checks and builds leave GitHub.

| Way | Now | 5x | 100x |
| --- | --- | --- | --- |
| Build once after landing | 8,200 min, $54 | 41,000 min, $270 | 820,000 min, $5,400 |
| Build in the checks | 15,500 min, $102 | 77,000 min, $510 | 1,550,000 min, $10,200 |

The tightest free limit is a private repository's 2,000 minutes a month. Both
ways are past it, and past the $10 a month Jim allows for CI and CD, so
cutting the compile itself comes before moving it onto Containers. Claude Code
effort: about three pull requests for either way.

## What a warm build folder saves (measured 2026-12-31)

The test the section above asked for, on a 4-core sandbox: each release
built from nothing, then again from only what the Rust cache keeps (the
dependencies, none of our own crates), with every source file as new as after
a checkout. Compile steps only; `rustc` 1.100.1, one run each.

| Release | Cold | From the cache | Cache size |
| --- | ---: | ---: | ---: |
| `pane/cloudflare` (snapshot, web app, Worker) | 161 s | 74 s | 96 MB for the Worker; `pane/` is 775 MB before compression |
| `bear_down/cloudflare` (web app, admin, CLI) | 279 s | 179 s | 217 MB |
| `blue_eel` and `blue_eel_bevy` (the Worker's own part left out) | 305 s | 197 s | 439 MB |

The final link-time optimization of our own crates is what is left, and no
cache keeps it: 114 of Bear Down's 179 seconds are its CLI.

Two more causes turned up:

- **A cache is written once and never updated, and a run without a release
  could write it.** The Nightly CI of 2026-12-27 (run 52140280232) saved
  `pane/cloudflare`'s after `mise run ci` alone, so its next deploys
  would compile the release cold until a lockfile changed. Now only a deploying
  project's own deploys save its cache.
- **A workspace member's cache was empty.** Cargo builds `pane/web` in
  `pane/target`, but the job cached `pane/web/target`. The 11 members now use
  their workspace's folder. In `bear_down/web`, clippy, build and test compile
  took 55 seconds from it instead of 91.

And the browser tests' debug builds without debug info (`[profile.wasm-dev]`,
`dx build` from nothing):

| App | Build before | After | wasm before | After |
| --- | ---: | ---: | ---: | ---: |
| `pane/web` | 99 s | 69 s | 115 MB | 4 MB |
| `cahokia/web` | 73 s | 53 s | 72 MB | 2 MB |
| `cookbook/web` | 77 s | 56 s | 82 MB | 4 MB |
| `bear_down/web` (had line tables only) | 68 s | 61 s | 32 MB | 4 MB |

## Can a bundle be handed over (checked 2026-12-31)

What deploys-2 asked to know before the build.

**Size.** Cloudflare refuses a request over 100 MB on the Free plan, so the
deploy service takes at most 95 MB, as our LFS store does. A Worker streams
the body straight into R2, so its 128 MB of memory doesn't matter.

| Bundle, as `.tar.gz` | Size | How it was read |
| --- | ---: | --- |
| `operate/events` (a plain Worker, like most of the others) | 0.2 MB | Built here |
| `deploy/service` | 0.3 MB | Built here |
| `bear_down/web`, without the guides `deploy:data` writes | 0.9 MB | Built here |
| `pane/web`, without its review decks and snapshot | 1.4 MB | Built here; the decks' PDFs and the snapshot are still to be measured, when its row in deploys-5 is picked up |
| Blue Eel | about 4 MB | The live files, compressed: 0.5 MB for the app's first file, 2.8 MB for the Bevy screen, and the split parts estimated |

All of these fit with room to spare. Two things don't belong in a bundle: a
Container's image, which goes to a registry, and the Psy-Ents' pictures and
PDFs, 102 MB that `deploy:data` brings from the LFS store.

**Identity tokens in a private repository on GitHub Free.** GitHub's docs name
no plan limit, and the token has a `repository_visibility` claim that can say
`private`. They don't promise it for GitHub Free either, and we can't try it
while the repository is public. The first landing after it goes private shows
it: the `hand-over` job fails if no token comes.

**Minutes.** The compile moves from one job to another, so it isn't counted
twice. The two extra jobs are a runner's set-up, about 1 to 2 minutes for each
landing that deploys a bundled project, on top of the compile.
