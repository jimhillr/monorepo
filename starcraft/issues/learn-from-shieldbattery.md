---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-22
---

When starcraft comes off hold, study
[ShieldBattery](https://github.com/ShieldBattery/ShieldBattery) (Jim,
2026-12-22: "likely super useful") before building multiplayer, replays or
a ladder. Reviewed at upstream `main` on 2026-12-22; nothing is copied yet.

## What it is

A community server and launcher for StarCraft: Remastered. It does not
reimplement the game: an Electron app (TypeScript) launches the player's
own copy and injects a Rust DLL (`game/`, Windows only, i686 and x86_64)
that hooks the real game for networking, observing, results and replays.
Around it: a React client, a Node (Koa, PostgreSQL, Redis) server, and a
newer Rust server (`server-rs/`: Axum, async-graphql, SQLx) with
matchmaking, ratings, leagues and map storage.

## Licenses (checked 2026-12-22)

| Code | License | What we may do |
| --- | --- | --- |
| ShieldBattery (all of it) | MIT | Reuse with the notice (`notice` in [licenses](../../standards/docs/licenses.md)) |
| [rally-point2](https://github.com/ShieldBattery/rally-point2) (QUIC relay netcode) | MIT OR Apache-2.0 | Reuse, take the MIT branch |
| [aise](https://github.com/neivv/aise) / `bw_dat` (game data structs) | Apache-2.0 | Reuse with the NOTICE (`notice-file`) |
| [whack](https://github.com/neivv/whack) (hooking) | MIT OR Apache-2.0 | Not useful: we don't hook a binary |
| [samase_scarf](https://github.com/tec27/samase_scarf) (finds addresses in the exe) | No license file | Read only, never copy |

Upstream's `game/AGENTS.md` asks forks to keep the credit and never use the
code on or against Battle.net. Honor both, and never ship Blizzard art,
sound, maps or data: ours stays an original Bevy RTS.

## What we could reuse or learn

1. **Deterministic lockstep and rollback.** `game/src/rollback/` snapshots
   fixed memory ranges and re-simulates when late inputs arrive, with
   state hashes and desync evidence. Our Bevy sim should be deterministic
   from day one (fixed-point or careful floats, ordered systems) so this
   design fits.
2. **Netcode.** rally-point2 (all Rust: QUIC datagram transport, relay,
   coordinator, load generator) is the likeliest direct dependency for
   multiplayer. Check its TLS for post-quantum key exchange first.
3. **Matchmaking and ratings.** `server-rs/src/matchmaking/` (matchmaker,
   rating distribution, history) is a reference for a ladder; ours would
   sit on Cloudflare and D1, not PostgreSQL and Redis.
4. **Replays.** `game/src/replay*.rs` and `common/replays*.ts`: replay
   naming, folders and seeking ideas for our own format.
5. **Game data model.** `bw_dat` documents how units, weapons and orders
   are laid out; useful as a checklist of what an RTS sim tracks, not as
   data to copy. Their path-finding sits on the game's own; keep our
   resources link on path finding as the main reference.
6. **Agent docs.** Their `AGENTS.md` and `game/gates.mjs` (one command
   prints PASS or FAIL per gate) are a good pattern for our `chores`.

## Done when

- A short decision in `starcraft/docs/decisions/` says which of 1 to 6 we
  adopt, which crates we depend on, and how notices ship.
- Any adopted crate passes `chores licenses` (LIC-001).
