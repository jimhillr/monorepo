---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Big files in LFS (forge decision 0021)"
order: 50
added: 2026-12-22
---

Add `chores big-files` ([forge decision 0021](../docs/decisions/0021-big-files-in-lfs-on-our-own-store.md) points 1 and 8) to the pre-push hook and CI on both forges: BIG-001 fails an added ordinary blob of 1 MiB or more; BIG-002 fails a file that matches an LFS pattern in any `.gitattributes` but is not a valid pointer; BIG-003 fails a change adding more than 10 MiB of ordinary blobs in total. Existing files over 1 MiB on main (today one 1.4 MB CSV fixture) go in `forge/big-files.toml` with a reason. Extend the root `.gitattributes` with the binary types in point 1, and add the rules to the standards (with a line in AGENTS.md: big files go in LFS). Done when a test branch with a 2 MB PNG fails with a message that says how to fix it, and main passes.
