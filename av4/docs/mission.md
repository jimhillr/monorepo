# AV4 mission

A first draft from Jim's message of 2026-12-24. Changing this file needs
Jim's review.

> This is software that I built way back in the 90s and early 20s. I still
> have customers that use it, but I can no longer maintain it due to it's
> legacy codebase. I'd like to reverse engineer this and port it to a Rust
> based application. (Jim, 2026-12-24)

## Mission

Keep AV4's customers working: the same program they know, doing the same
sums, on a codebase that can be maintained for another twenty years.

## What that means

1. **The same answers.** An order adds up to the same cent, a balance has
   the same name, a report shows the same figures. The original is the
   specification; where the port differs, it says so and why.
2. **The same look.** "Try to keep the visuals exactly as they are (noting
   that it uses the old windows UI framework, so don't go crazy trying to
   make it perfect, just as similar as possible using modern technical
   paradigms)." (Jim, 2026-12-24)
3. **Their data comes with them.** A customer opens their old database
   and carries on.
4. **Their data stays theirs.** It lives in a file on their computer. No
   account, no server, no tracking
   ([user trust](../../standards/docs/user-trust.md)).
5. **Proven, not assumed.** "Ultimately, we should have a set of
   requirements defined based on the original codebase that are all
   passing on the new codebase." (Jim, 2026-12-24)

## Stack

Jim, 2026-12-24: a desktop application, built with Dioxus for the
desktop, with the original's built-in Microsoft database ported to
SQLite.
