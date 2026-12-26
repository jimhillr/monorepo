---
name: Weekly credit pacer
runner: claude
schedule: "53 * * * *"
timezone: UTC
state: live
trigger: trig_01J1n88UNSdotjQxzpNtB5qs
pauses_itself: true
---

# Weekly credit pacer scheduled task

The prompt of the "Weekly credit pacer" scheduled task in the Claude
project (it was the "Credit window check" until 2026-12-05): every hour
at :53 UTC it starts a fresh run (a short project thread) that reads the
usage, counts the working threads, asks the coordinator to start threads
when the week is behind pace, and resolves its own thread. No standing
thread runs the process (Jim, 2026-11-28), and the task is never bound to
the coordinator's session. The rule and its reasoning are in
[genai decision 0001](../../../genai/docs/decisions/0001-weekly-credit-pacing.md),
which replaced the five-hour rule of
[decision 0013](../decisions/0013-credit-window-scheduler.md). When this
file changes, an agent recreates the scheduled task with the new prompt
once the PR merges (a task that starts fresh runs can't be edited in
place), and says so in its thread.

Once the week reaches 90% used, the pacer pauses itself until the
weekly reset (Jim, 2026-12-11: "Lets modify the credit pacer somehow so
that when we are out of credits it stops running until the next cycle.
So once we get to 90% of credit usage we turn it off."). Step 0 of the
prompt switches the task off and asks the coordinator to remind Jim at
the reset (Fridays 05:00 UTC). Jim turns it back on at claude.ai, one
tap (Jim chose this on 2026-12-12). Agent tools can switch a task that
starts fresh runs off, but they can't switch it on or change its
schedule, so a run can't bring itself back. `pauses_itself: true` lets
`chores schedules --live` accept the task switched off while the doc
says `live` (SCH-002).

History:

- 2026-11-27: created (Jim: "kick off work as our credit window begins to
  close to maximize our use of the 5 hr credits. Have that process run all
  the time").
- 2026-11-27: moved from the coordinator's session to the credit window
  thread's session, after the first run had no tools to read usage or
  start threads. Verified the same day.
- 2026-11-27: every unresolved thread, blocked ones included, counts
  toward the 30 cap (the coordinator's count), and the thread list is
  paged to the end.
- 2026-11-27: no cap on open threads (Jim: "Lets remove the 30 caps in
  an effort to keep credit window maximized. I will catch up
  eventually").
- 2026-11-27: default per-thread cost 0.04 an hour, measured that day.
- 2026-11-27: the burn rate also uses the rate since the last burst, after
  8 new threads moved the window 16 points in 8 minutes.
- 2026-11-27: `allowed_warning` (the 90% notice) is not a stop; only
  overage or a `rejected` status is.
- 2026-11-28: a fresh run each hour instead of waking the standing credit
  window thread (Jim: "We shouldn't have a thread running this process.
  Can we use a schedule task instead?"). Each run resolves its own thread;
  the burn rate uses a pair of events 10 to 30 minutes apart, since a run
  can't remember the last one; easing off also skips floor threads.
  Verified the same day.
- 2026-11-28: the coordinator picks the new threads' issues with
  `chores next-task --count n --working <projects>`, which prefers product
  issues while products are under half of recent work (Jim: "at least 50%
  of all of my claude credits are being used on product work"). Step 5
  now lists one project per working thread so the coordinator can pass
  it.
- 2026-11-29: back on after the GitHub suspension pause, with agent
  actor runs as the overflow (Jim chose "Credit window starts them",
  decision 0036): threads the forge write budgets can't take become
  `run-an-actor` runs, which make no forge writes. The coordinator's
  session id and the forge names are updated.
- 2026-11-29: actor runs need headroom in both windows: only on a
  burst, only while the week is behind an even pace (`u7 < e`), and at
  most 4 per run (Jim: "don't overdo audits unless there is both hourly
  window and weekly window headroom").

- 2026-12-05: replaced by the weekly pacer and renamed "Weekly credit
  pacer" (Jim: "Lets build a pacing system that uses up our weekly
  credits in about 6 days. I wouldn't worry too much about the hourly
  credits. With the goal being a 50/50 split between product work and
  other work"), genai decision 0001. The five-hour window is now only a
  hard stop. The prompt no longer names the coordinator's session (it
  changes): the run reads its own session's events, which are
  account-wide. Recreated as `trig_018Qg5CEBGqpH6HjfeoaW7yn` (the old
  `trig_01Mf82qfihmD7Zz2A2nDo4mN` was deleted; fresh-run tasks still
  can't be edited in place).
- 2026-12-12: pauses itself at 90% of the week until the reset, after
  it fired hourly from 2026-12-10 to 12-12 with the week at 100% and
  every run failed, leaving about 30 failed threads (Jim, 2026-12-11).
  The first version (PR 1393) moved its own schedule to the hours after
  the reset, but agent tools can't change this kind of task, so it
  switches itself off instead and Jim turns it back on (Jim, 2026-12-12).
  New `pauses_itself` front matter field for SCH-002.
  Recreated as `trig_01J1n88UNSdotjQxzpNtB5qs` with the new prompt;
  `trig_018Qg5CEBGqpH6HjfeoaW7yn` was deleted (agent tools refuse prompt
  and schedule changes on this kind of task).

## Prompt

```text
Weekly credit pacer (hourly) for Jim's Claude project on the monorepo (GitHub jimhillr/monorepo and GitLab jim.hill.r/monorepo are parallel forges; new PRs go to GitHub). Rule: genai/docs/decisions/0001-weekly-credit-pacing.md; this prompt is kept in standards/docs/scheduled-tasks/weekly-credit-pacer.md on main. Jim, 2026-12-05: "Lets build a pacing system that uses up our weekly credits in about 6 days. I wouldn't worry too much about the hourly credits. With the goal being a 50/50 split between product work and other work." This run is short and cheap (no repo clone, no code work, no checklist, no post to Jim unless step 6 says so), and it resolves its own thread at the end.

0. Pause at 90%. Read usage as in step 1 first. If u7 >= 0.90 or seven_day status is "rejected": find this task with list_triggers (name "Weekly credit pacer", recurring true) and call update_trigger on it with enabled false. Send ONE message_coordinator: "Weekly credit pacer (scheduled task, genai decision 0001): switched itself off at u7 = <u7>. Start no new threads until the weekly reset at <seven_day resetsAt, UTC>. Set a reminder for that time to ask Jim to turn the Weekly credit pacer back on at claude.ai (agent tools can't switch it on)." Then resolve and end as in step 6, skipping steps 1 to 5.
1. Read usage. Call list_events (claude-code-remote) on your own session (its session_... id is in the claude.ai/code/session_... link in your context) with kinds ["rate_limit_event"] and limit 100. Each event's rate_limit_info is account-wide: unifiedWindows.five_hour {utilization u5, resetsAt, status}, seven_day {utilization u7, resetsAt, status}, isUsingOverage. The newest event gives u5, u7 and the resets. d = days to the seven-day reset.
2. Count W = threads in state working (list_threads with state "working", paging with next_cursor; don't count this thread or other "Weekly credit pacer" or "Credit window check" threads). Note one project per working thread, from its title ("repo" when it belongs to no one project).
3. Per-thread cost t7. Find an event 2 to 6 hours older than the newest with the same seven_day resetsAt (your session is too new: read the earlier "Weekly credit pacer" run sessions or the project coordinator session from list_sessions, paging back with before_id). t7 = (rise in u7 per hour) / W. If there is no such pair, the rise is 0, or W is 0: t7 = 0.0015.
4. Rule. STOP if isUsingOverage is true or seven_day status is "rejected". HOLD-5H if five_hour status is "rejected" or u5 >= 0.90: n = 0, no floor threads, until the five-hour reset. Otherwise the five-hour window is ignored. Line: x = 7 - d, L = min(1, x / 6), gap g = L - u7. AHEAD if g < 0: n = 0, no floor threads. BEHIND if g >= 0: Wstar = ceil((1/144 + g/12) / t7), n = max(0, min(8, max(5, Wstar) - W)).
5. Act. Only when n > 0, STOP or HOLD-5H, send ONE message_coordinator starting "Weekly credit pacer (scheduled task, genai decision 0001):", naming the action, n, the numbers (u7, d, L, g, t7, Wstar, u5, W) and the project of each working thread. BEHIND with n > 0: "start n threads. As many as the forge write budgets allow (standards/reviewers.toml: at most 5 threads touching a forge, new PRs today under the day's limit) run start-a-new-task, one project each, skipping on-hold projects and mise migration files, picked with chores next-task --count <that many> --working <those projects>, which keeps half the work on products (Jim, 2026-12-05: 50/50 product and other work). Start the rest as agent actor runs with run-an-actor (standards/actors.toml, decision 0036), product actors first while products are under half, one run per actor and target, at most 4" (actor runs only when g > 0; say "actor runs allowed: k" with k = min(4, n)). HOLD-5H: "start no new threads until the five-hour reset at <time UTC>". STOP: "overage or a rejected seven-day status: start nothing and tell Jim". The coordinator starts the threads. AHEAD, or BEHIND with n = 0: send nothing.
6. Only if usage can't be read (no rate_limit_event, renamed fields, missing tools), or on STOP, post_message one line for Jim saying what failed. Then call set_thread_resolved with resolved true, and end the turn with no_reply_needed.
```
