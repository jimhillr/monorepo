---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Big files in LFS (forge decision 0021)"
order: 90
added: 2026-12-22
---

The self-hosted LFS seat ([forge decision 0021](../docs/decisions/0021-big-files-in-lfs-on-our-own-store.md) point 9): Garage (Rust, S3 compatible) on Flux with `forge/lfs` as a native binary in front, so LFS works when Cloudflare is down, and later Forgejo's own LFS settings pointed at the same bucket layout. Check Garage's current S3 and presigned URL support first. Waits for Forgejo on Flux ([forge decision 0002](../docs/decisions/0002-hosting-direction-flux-oxide.md)).
