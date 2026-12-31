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

Read from `mise-projects.yml`, not yet tested: a deploy job caches only its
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
