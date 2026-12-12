# 0001: Pace Claude work by the seven-day window, used up in about 6 days

- Status: Proposed (Jim asked for it, 2026-12-05)
- Date: 2026-12-05
- Number: project-local (genai decision 0001)
- Supersedes: the five-hour burst rule of repo-wide
  [decision 0013](../../../standards/docs/decisions/0013-credit-window-scheduler.md)
  (its product share and "fresh run each hour" parts still hold)
- Related: [scheduled task prompt](../../../standards/docs/scheduled-tasks/weekly-credit-pacer.md),
  [orchestration](../orchestration.md),
  [decision 0036](../../../standards/docs/decisions/0036-audits-for-spare-credits.md)

## Context

Jim, 2026-12-05: "Lets build a pacing system that uses up our weekly
credits in about 6 days. I wouldn't worry too much about the hourly
credits. With the goal being a 50/50 split between product work and
other work."

Decision 0013 chased the five-hour window: burst threads whenever a
five-hour window would end under 85% used. That kept every five-hour
window busy, but it spent the seven-day window early. On 2026-12-05 the
week (reset 05:00 UTC) was 32% used after 16 hours, about three times an
even pace, and on 2026-12-01 to 12-04 usage ran out entirely and work
stopped for days. The five-hour window refills every five hours; the
seven-day window is the one that runs out.

What we can read is unchanged: every session's `rate_limit_event` holds
account-wide `unifiedWindows.five_hour` and `seven_day`
`{utilization, resetsAt, status}` and `isUsingOverage`. `seven_day`
utilization is reported in whole percent, so its rate needs samples
hours apart, not minutes.

### Options

| Option | Money | Free-tier effect | Build effort |
| --- | --- | --- | --- |
| A. Keep decision 0013's five-hour bursts | $0 | Runs the week out in 3 to 4 days, then nothing runs | None |
| B. Pace the seven-day window along a straight line to 100% at day 6; five-hour window only as a hard stop (chosen) | $0 | Week used up by about day 6, with a day's slack for Jim's own asks and misses | One PR, one scheduled task recreated |
| C. A flat 5 working threads, no telemetry | $0 | Under-uses some weeks, overruns others | None |

## Decision

Option B. The hourly scheduled task "Weekly credit pacer" (a fresh run
each hour, like decision 0013 option E, never bound to the coordinator's
session) reads the usage, counts the working threads, and messages the
coordinator with how many threads to start. Its prompt is in
[weekly-credit-pacer.md](../../../standards/docs/scheduled-tasks/weekly-credit-pacer.md).

### The rule

Let `u7` and `u5` be the seven-day and five-hour utilization, `d` the
days to the seven-day reset, `W` the threads working now.

0. **Pause at 90% (Jim, 2026-12-11).** `u7 >= 0.90`, or the seven-day
   status `rejected`: the pacer switches itself off and starts nothing,
   and the coordinator reminds Jim at the seven-day reset to switch it
   back on (Jim chose that on 2026-12-12: agent tools can switch this
   kind of task off but not on, or change its schedule). Jim: "Lets
   modify the credit pacer somehow so that when we are out of credits it
   stops running until the next cycle. So once we get to 90% of credit
   usage we turn it off." From 2026-12-10 to 12-12 it kept firing hourly
   with the week at 100%, and every run failed, leaving about 30 failed
   threads.
1. **Stop.** `isUsingOverage` true, or the seven-day status `rejected`:
   start nothing and tell Jim (the overage rule in AGENTS.md wins).
2. **Five-hour hard stop.** Five-hour status `rejected`, or `u5 >= 0.90`:
   hold, start nothing, not even floor threads, until the five-hour
   reset. Otherwise the five-hour window is ignored.
3. **The line.** Elapsed days `x = 7 − d`; target `L = min(1, x / 6)`;
   gap `g = L − u7` (positive means behind).
4. **Ahead.** `g < 0`: hold, `n = 0`, no floor threads. Running threads
   finish their work.
5. **Per-thread cost.** `t7` = the rise in `u7` per hour between the
   newest event and one 2 to 6 hours older in the same seven-day window,
   divided by the average working threads (`W` now). With no usable pair
   or a zero rise, `t7 = 0.0015` an hour (a first guess: on 2026-12-05 the week reached 0.32 in about
   16 hours of a burn-down with well over 10 threads working).
6. **Behind.** `g >= 0`: the threads needed to close the gap over 12 hours
   and then hold the line are `W* = ceil((1/144 + g/12) / t7)` (the line
   rises 1/144 an hour). Start `n = min(8, max(5, W*) − W)`, at least 0.
   The 5-thread floor of [genai/AGENTS.md](../../AGENTS.md) applies only
   while behind.

### Product and other work, 50/50

The coordinator picks issues with `chores next-task --count n --working
<one project per working thread>`, which prefers product issues while
products are under half of the working threads and last week's merges
(decision 0013 "Product share"). Threads the forge write budgets can't
take become `run-an-actor` runs, at most 4 a check and only while behind
(`g > 0`); they count as other work unless the actor is a product's.

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now | $0 (inside the plan; overage is disabled) | The seven-day window: used up by about day 6 | 24 short runs a day, about 0.5% of a five-hour window each, none once the week is 90% used |
| 5x projects | $0 | Same window; more issues compete for it, so the product share and priority order decide more | Same runs |
| 100x projects | $0 | Same window; most issues wait, and a bigger plan would need Jim's sign-off | Same runs |

## Downsides

- A week that starts with a burst (like 2026-12-05) holds new work for
  a day or more until the line catches up. Jim's own asks still start
  threads; the pacer only governs extra work.
- `t7` from whole-percent samples is coarse. The default and the 12-hour
  catch-up are first guesses; each run reports its numbers so a later PR
  can tune them.
- Day 6 to 7 has no new work planned. If the week ends with credits left,
  move the line to 6.5 days.
- Once the pacer switches itself off at 90%, it stays off until Jim
  turns it back on. If the reminder is missed, the next week runs with
  no pacer and the coordinator starts only Jim's own asks.
