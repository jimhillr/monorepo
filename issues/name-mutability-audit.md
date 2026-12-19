---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Every name can change / Phase 1: audit"
order: 10
added: 2026-12-19
---

Add a `chores name-mutability` check to the audit for [standards/docs/name-mutability.md](../standards/docs/name-mutability.md) (NAM-202, NAM-203, NAM-207). It reads every `wrangler.toml` (`name`, `database_name`, `bucket_name`, queues) and the infra stacks, and fails a fixed-name kind from the standard's table whose name is not `jimhillr-<kind>-<lifecycle>-<8 Crockford base32 chars>`, unless it is in a baseline `standards/fixed-names.toml` that only shrinks (seed it with today's names: the four D1 databases, every Worker and Pages project). It also fails an ID without a `<project>/docs/resources/<id>.toml` record, a record without an ID in use, two records with the same ID, a lifecycle code that is not `p`, `s`, `d` or `l` plus a rank, and a record whose `lifecycle` differs from its ID; and it adds `chores resource-id new --kind <kind> --lifecycle <code>` that prints a fresh ID not used in any record. Teach FT-006 in `standards/scripts/free-tiers.sh` (or its Rust port) to accept `jimhillr-pages-p1-<id>`, and drop the "don't create a new Pages project" line from [naming.md](../standards/docs/naming.md). Register the subcommand in its own module (small files).
