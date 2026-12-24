---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Get infra's line coverage over the 80% minimum (COV-001, [testing.md](../../standards/docs/testing.md#code-coverage)), so the Nightly coverage run stops failing on it. On 2026-12-23 it was 73.33% (14,472 of 19,736 lines). Our own code is at 91.7% (6,738 of 7,350); the gap is the generated provider bindings in [src/tfschema](../src/tfschema), at 62.4% (7,734 of 12,386), where most lines are attributes no stack sets. Tests that only call generated setters would check nothing, so first settle whether generated code should count: leaving src/tfschema out of [coverage.sh](../../standards/scripts/coverage.sh)'s count is a change to the standard and needs Jim's yes. If it must count, bind only the attributes the stacks use. The least covered of our own files are src/mint/io.rs (0%), src/mint/cli.rs (23%) and src/synth.rs (66%); test those either way, with a pretend vendor instead of a live one.
