# Time: instants, dates and the 2038 clock problem

How we keep, send and compute times so that nothing we build breaks in
2038, in 2106 or when a long expiry crosses either. Jim, 2026-12-18: "Can
we have an investigation into the 2038 clock problem and make sure our
standards have remediations for it. We should try to use technologies
resilient to it."

A signed 32-bit count of seconds since 1970 runs out at
2038-01-19T03:14:07Z; an unsigned one at 2106-02-07. A date in the future
(an expiry, a retention period, a schedule) crosses those edges years
early. The investigation, with what each format and platform allows, is
[research/2026-12-y2038-audit.md](research/2026-12-y2038-audit.md); the
decision is [decision 0046](decisions/0046-y2038-time-safety.md).

## Rules

| ID | Rule | Enforcer (phase) |
| --- | --- | --- |
| TIME-101 | Keep an instant in 64 bits | Review now; `chores` time-width check (2) |
| TIME-102 | A 32-bit duration is short and names its unit | Review |
| TIME-103 | Never cast a time to `usize` or `isize` | Clippy `cast_possible_truncation` (QUAL strict profile); `chores` check (2) |
| TIME-104 | Time columns are 64-bit or RFC 3339 text | Review now; `chores` check (2) |
| TIME-105 | Wire and file formats carry 64-bit times | Review |
| TIME-106 | Date math uses one library, not hand-written code | Review; [issue](../../issues/one-date-library-tested-past-2038.md) (3) |
| TIME-107 | Time code is tested past 2038 and 2106 | Review; [issue](../../issues/one-date-library-tested-past-2038.md) (3) |
| TIME-108 | No time is clamped or used as a sentinel | Review |
| TIME-109 | Platforms, file systems, clocks and vendors keep 64-bit time | Review of every vendor and self-hosted choice |

- **TIME-101: keep an instant in 64 bits.** An instant (a point in time)
  is an `i64` or `u64` count of seconds or milliseconds since
  1970-01-01T00:00:00Z, UTC, with the unit in its name
  (`expires_at_ms`), or a library type (`chrono::DateTime<Utc>`,
  `jiff::Timestamp`), or RFC 3339 text in UTC. Prefer `i64` in new code:
  it matches SQLite and D1 and allows dates before 1970. Never `i32`,
  `u32`, `usize`, `isize` or `f32`. An `f64` is allowed only where the
  value is a JavaScript time (milliseconds, exact to 2^53).
- **TIME-102: a 32-bit duration is short and names its unit.** A
  duration is a `std::time::Duration` or a 64-bit count. A 32-bit one is
  allowed only when an API asks for it (a `web-sys` timeout is an `i32`
  of milliseconds) and the value is a bounded constant well under 24 days,
  with the unit in its name (`TOKEN_TIMEOUT_MS`).
- **TIME-103: never cast a time to `usize` or `isize`.** Workers build
  for `wasm32`, where `usize` is 32 bits, so a millisecond count in one
  wraps every 49.7 days. Do the arithmetic in `u64` or `i64` first
  (`now_ms / 60_000 % 2 == 0`), and cast only a value that is already
  small, with `try_from` rather than `as`.
- **TIME-104: time columns are 64-bit or RFC 3339 text.** In SQLite and
  D1, `INTEGER` (up to eight bytes) for a count or `TEXT` for RFC 3339.
  In Postgres, `timestamptz` or `bigint`, never `integer`. Never MySQL's
  `TIMESTAMP` type, which ends in 2038. The migration says, in a comment
  or the column name, whether a count is seconds or milliseconds.
- **TIME-105: wire and file formats carry 64-bit times.** JSON carries a
  time as a number (JavaScript reads it exactly to 2^53) or as RFC 3339
  text; JWT `exp`, `iat` and `nbf` stay JSON numbers. A binary format we
  define uses a 64-bit field. When we write a format someone else
  defined, we don't rely on its 32-bit time fields: ZIP's `UT` extra
  field and gzip's `MTIME` are not where we keep a time that matters.
- **TIME-106: date math uses one library, not hand-written code.**
  Calendar conversions, time zones, leap years and adding months go
  through `chrono` (Adopt, already in `cookbook`, `cost` and `evals`;
  `default-features = false` keeps it small on `wasm32`), or a shared
  library of ours that wraps it, never a new `days_from_civil`. `jiff` is
  under Assess until its 1.0. In a Worker, "now" comes from JavaScript
  (`worker::Date::now()`, `js_sys::Date::now()`), never
  `std::time::SystemTime`, which panics on `wasm32-unknown-unknown`.
- **TIME-107: time code is tested past 2038 and 2106.** Code that
  converts, parses, formats or stores an instant has tests at
  2038-01-19T03:14:08Z (2^31 seconds), 2106-02-07T06:28:16Z (2^32
  seconds) and 9999-12-31T23:59:59Z, and they round-trip.
- **TIME-108: no time is clamped or used as a sentinel.** "Never
  expires" is `None` (or a missing column value), not `i32::MAX`,
  `0xFFFF_FFFF` or 2038-01-19. Long expiries, retention periods and
  schedules are computed with the same 64-bit types and never cut short
  to fit.
- **TIME-109: platforms, file systems, clocks and vendors keep 64-bit
  time.** Run only on 64-bit time: a 64-bit OS and architecture, or a
  32-bit one with a 64-bit `time_t` (Linux 5.6 or later with glibc 2.34
  or later built with `_TIME_BITS=64`, or musl 1.2 or later; never
  Debian's i386 port, which keeps 32-bit `time_t`). File systems are
  ZFS, btrfs, ext4 with 256-byte inodes (the default) or XFS with
  `bigtime` (the default since xfsprogs 5.15). Clocks sync with an NTP
  client that handles the 2036 era (chrony). Before a vendor is approved,
  its API's time fields are checked: one that sends or stores 32-bit
  times is a reason to pick another seat. This applies to every
  self-hosted seat in the [vendor register](../../reliability/docs/vendors.md),
  Forgejo on Flux and Oxide included.

## Preferred technologies

| Job | Use | Avoid |
| --- | --- | --- |
| Instants in Rust | `i64` with the unit in the name, `chrono::DateTime<Utc>` | `i32`, `u32`, `usize`, `f32`, `time_t` from `libc` |
| "Now" in a Worker or the browser | `worker::Date::now()`, `js_sys::Date::now()` | `std::time::SystemTime` on `wasm32` |
| Calendar math | `chrono` (Adopt), `jiff` after 1.0 (Assess) | A new hand-written conversion |
| Database columns | SQLite / D1 `INTEGER` or RFC 3339 `TEXT`; Postgres `timestamptz` | MySQL `TIMESTAMP`, Postgres `integer` |
| On the wire | JSON numbers, RFC 3339 text | 32-bit binary fields |
| Hosts we run | 64-bit Linux or illumos, ZFS, ext4 (256-byte inodes), XFS `bigtime`, chrony | 32-bit `time_t` builds, i386, XFS without `bigtime`, old ntpd |
