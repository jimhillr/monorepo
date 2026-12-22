---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Big files in LFS (forge decision 0021)"
order: 10
added: 2026-12-22
---

Build `forge/lfs`, the Rust library from [forge decision 0021](../docs/decisions/0021-big-files-in-lfs-on-our-own-store.md) points 2, 3 and 5: the Git LFS batch API (`basic` transfer, upload and download, `/locks` answers 404 so clients skip locking), a storage trait with an R2-binding backend and an S3 SigV4 backend (for Backblaze B2 and Garage), objects keyed `ab/cd/<sha256>`, every upload hashed and its size checked before it is kept, a 95 MB per-object refusal, and a byte quota (8 GB) read from config that refuses uploads past it with a clear message. No Python, no JavaScript. Done when unit tests cover the batch answers, a bad hash, a wrong size, the quota and the 95 MB refusal, and a test against a local S3 (Garage in a container) uploads and downloads with real `git lfs push` and `git lfs fetch`.
