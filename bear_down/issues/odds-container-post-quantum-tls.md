---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Odds on events / Phase 7: Start on a final"
order: 71
added: 2026-12-21
---

The odds Container's one outbound call, `games.csv` from nflverse, uses the CLI's `reqwest` with `rustls` on `ring` and its own bundled `webpki-roots` (`cli/Cargo.toml`). [IMG-004](../../standards/docs/containers.md#rules) and security rule 6 want `rustls` on `aws-lc-rs`, for the hybrid ML-KEM key exchange, with roots read from the base's `/etc/ssl/certs`. Phase 1 ([odds-compute-container-seat](odds-compute-container-seat.md)) shipped the image without that change, so the CLI's release step and the Container keep one TLS stack.

Before phase 3 turns the seat on: switch the CLI to `reqwest`'s `rustls-tls-native-roots-no-provider` (or the 0.13 line's default `aws-lc-rs` provider), install `aws-lc-rs` as the process's crypto provider at start, check that the Alpine build stage still builds it without extra packages (IMG-003), and add the CLI to the cryptography inventory as post-quantum. Check that `bear_down compute serve` in the image downloads `games.csv` with `--read-only --user 65532`, and that the GitHub Actions release step still does.
