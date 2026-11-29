---
kind: todo
priority: backlog
added: 2026-11-28
runbook: forge/docs/decisions/0001-provider-agnostic-processes.md
---

# Create the jimhillr-automation GitHub App

- Owner: Jim

## Requirement

A GitHub App owned by jimhillr, installed on `jimhillr/monorepo`, for auto-approval, labels and the mirror push. It replaces the jimhillr-reviewer account plan.

## Why it can't be automated

App creation and the private key need the owner, and agents never hold the key.

## Runbook

To be written in phase 2. Until then: [decision 0001](../../decisions/0001-provider-agnostic-processes.md)
