# 0046: Keep every time in 64 bits, tested past 2038, with one date library

- Status: Accepted (Jim approved PR 1712, 2026-12-19 08:08 UTC)
- Date: 2026-12-19
- Deciders: Jim
- Asked by: Jim, 2026-12-18 23:20 UTC: "Can we have an investigation into
  the 2038 clock problem and make sure our standards have remediations
  for it. We should try to use technologies resilient to it."
- Standard: [time.md](../time.md) (TIME rules)
- Research: [2026-12-y2038-audit.md](../research/2026-12-y2038-audit.md)
- Related: [decision 0004](0004-database-engine.md) (files, SQLite, D1),
  [decision 0015](0015-code-quality-process.md) (strict clippy profile),
  [vendor redundancy](../../../reliability/docs/vendor-redundancy.md)
  (the self-hosted seat)

## Context

A signed 32-bit count of seconds since 1970 overflows at
2038-01-19T03:14:07Z, and dates in the future (expiries, retention,
schedules) cross it sooner. We audited the repo on 2026-12-19
([research](../research/2026-12-y2038-audit.md)) and found no Y2038 bug:
instants are `u64`, `i64`, RFC 3339 text or JavaScript numbers, D1 and
SQLite columns are eight-byte `INTEGER` or text, every native target is
64-bit, and our vendors use 64-bit or text times.

What we did find are the ways one could come in: Workers build for
`wasm32`, where `usize` is 32 bits and `forge/merger` already casts times
to it; twelve hand-written calendar conversions, none tested past 2038;
no written rule about time types, so nothing stops a new `u32`
timestamp; and a self-hosted seat (Forgejo on Flux, then Oxide) whose
operating systems, file systems and clocks we will choose ourselves.

## Decision

1. **Adopt the TIME rules** (TIME-101 to TIME-109) in
   [time.md](../time.md): 64-bit instants, short named 32-bit durations
   only, no time in `usize`, 64-bit or RFC 3339 columns and wire formats,
   one date library, tests at 2^31 and 2^32 seconds and 9999, no clamped
   or sentinel times, and 64-bit time on every platform, file system,
   clock and vendor we choose.
2. **Preferred technologies:** `chrono` for date math (Adopt; already in
   three projects, open source, $0), `jiff` under Assess until its 1.0,
   SQLite and D1 `INTEGER` or RFC 3339 `TEXT`, JSON numbers or RFC 3339
   on the wire, and for hosts we run: 64-bit Linux or illumos, ZFS, ext4
   with 256-byte inodes or XFS with `bigtime`, and chrony. MySQL's
   `TIMESTAMP`, 32-bit `time_t` builds and Debian's i386 port go on Hold.
3. **Phases**, each an issue file:
   - Phase 1 (this record): the standard, the research and the issues.
   - Phase 2: a `chores` check in the audit for 32-bit time fields, time
     columns and time-to-`usize` casts
     ([issue](../../../chores/issues/time-width-check.md)), and the
     `forge/merger` casts fixed
     ([issue](../../../forge/issues/merger-time-casts-u64.md)).
   - Phase 3: the twelve calendar conversions replaced by one library,
     with boundary tests
     ([issue](../../../issues/one-date-library-tested-past-2038.md)).
   - Phase 4: the radar blips
     ([issue](../../issues/radar-time-libraries.md)).

## Downsides

- The `chores` check matches names and types, so it will miss a time in
  a field with an odd name and flag a 32-bit counter whose name sounds
  like a time; waivers carry a TIME rule ID, as QUAL-504 waivers do.
- Moving twelve conversions onto `chrono` adds a dependency to crates
  that kept their own to stay small, mostly Workers on `wasm32`; with
  default features off it adds tens of kilobytes, which the Worker size
  budgets in the performance domain will show.
- We can't see inside a vendor. TIME-109 checks what their API shows, and
  a vendor's own storage could still break; the reliability domain's
  second seat is the answer to that, not this record.

## Cost at scale

No new vendor and no runtime cost: the rules are review and an audit
pass over source files that takes seconds.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (about 85 Rust packages, 10 migrations) | $0 | None new: the audit already runs in the hooks and PR CI, inside GitHub's 2,000 private minutes and GitLab's 400 | Phases 2 to 4: about 3 threads, then nothing standing |
| 5x (about 425 packages) | $0 | None new | Waivers reviewed in the weekly quality triage |
| 100x (about 8,500 packages) | $0 | None new: one more `chores` pass, still seconds | Same triage; a self-hosted fleet adds a TIME-109 check to each host's IaC |
