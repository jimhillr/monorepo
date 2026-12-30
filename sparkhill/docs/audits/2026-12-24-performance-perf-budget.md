# Blue Eel perf-budget audit, 2026-12-24

- Actor: performance
- Audit: perf-budget
- Target: sparkhill

## Since last look

Since [2026-11-29](2026-11-29-performance-perf-budget.md), the largest paint
went from 2.88 s to 1.12 s on `/` and from 2.86 s to 1.12 s on `/letter`, so
it is inside its budget. The first visit grew from 353 KB to about 590 KB.
That run used a local build and this one the live site, so compare them
loosely. Blue Eel also has an API now, checked here for the first time.

## Scope

The live site at `19e7af57`, which is also `main`, and the API
(`blue_eel_manage_worker`) with pull request
[2106](https://github.com/jimhillr/monorepo/pull/2106) (class pages read in
one query).

- Live site: Lighthouse 12 with its default phone emulation, one visitor at
  a time. No load on production (PERF-201).
- API: its 18 load evals on a sandbox machine, `wrangler dev --local`.

Speed, medians of three runs, except `/help`, which had one:

| Page | Score (90) | LCP (2.5 s) | FCP (1.8 s) | TBT (200 ms) | CLS (0.1) | Weight (1 MB) | JS + wasm (600 KB) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `/` | 100 | 1.12 s | 1.12 s | 77 ms | 0 | 591 KB | 579 KB |
| `/letter` | 100 | 1.12 s | 1.12 s | 68 ms | 0 | 590 KB | 579 KB |
| `/grown-ups` | 99 | 1.13 s | 1.13 s | 98 ms | 0 | 590 KB | 579 KB |
| `/help` | 96 | 1.27 s | 1.27 s | 218 ms | 0 | 615 KB | 579 KB |

Of the 18 load evals, 15 passed the first time. `api-tracings-under-load`
(203 ms) and `api-guardian-under-load` (101 ms) missed their 100 ms p95 once
and passed when repeated (80 ms and 37 ms), so those misses look like noise
from the machine. The third is finding 1.

## Findings

1. **A load eval asks an address that moved, and starts failing builds after
   December 30** (fix, priority). Every request of `api-feedback-under-load`
   fails, because the experts' notes are now at `/api/notes`. Asked there, it
   passes.
   Fixed the same day by [pull request 2153](https://github.com/jimhillr/monorepo/pull/2153).
2. **The API's bundle is just over 1 MB** (fix). 1,031 KiB compressed; about
   953 without the function names it still carries.
   Fixed on 2026-12-30: built for size and without those names, it is about
   965 KiB.
3. **The sharing page and a class's progress read one learner at a time**
   (todo). Up to about 400 queries for an expert with many shares. Pull
   request 2106 fixes this on two other pages, and no eval covers these.
   The sharing page was fixed on 2026-12-30, with a load eval. A class's
   progress goes with schools, which Blue Eel is removing.

## Smaller notes

- JavaScript and wasm are 21 KB under their budget. The translations in pull
  request [2126](https://github.com/jimhillr/monorepo/pull/2126) fit if they
  are built in as Rust (7 KB) and not with Fluent (30 KB), as its decision
  already says.
- `/help` was over the blocking time budget in its only run. Measure it
  again before acting on it.
- The programs and schools pages with 2106 answer in 36 ms and 39 ms (p95)
  at 20 requests a second.

## Already tracked

- Load evals for `/api/questions`, `/api/start` and `/api/whats-new`:
  [blue-eel-api-load-evals-expert-routes.md](../../issues/blue-eel-api-load-evals-expert-routes.md).
- One read per class: pull request 2106.
- Checks for bundle size, startup and query plans:
  [perf-phase-6-perf-check.md](../../../performance/docs/issues/perf-phase-6-perf-check.md).

## Not checked

- Tracing speed on a phone (PERF-301, PERF-302); its evals run after each
  deploy.
- The signed-in pages in a browser, real learners' speed, CPU time per
  request (PERF-203), Worker startup (PERF-702) and query plans (PERF-704).
