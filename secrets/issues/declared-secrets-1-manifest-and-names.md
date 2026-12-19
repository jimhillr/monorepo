---
kind: todo
priority: priority
tags: [agent-generated]
epic: "secrets / Declared secrets / Phase 1: declarations and the static name check"
order: 10
added: 2026-12-08
---

Phase 1 of [secrets decision 0003](../docs/decisions/0003-declared-secrets-named-by-kind.md). Define the `docs/secrets.toml` schema (name, kind secret or plain, targets, credential level, rotation, runbook; never a value) and add one to every project that owns a secret, starting with sponsor, infra, forge and secret management. Add a `chores secrets check` command, run by the audit as a new SEC rule in [security.md](../../standards/docs/security.md): no plain variable in a `wrangler` config, workflow `vars.` or GitLab CI file ends in `_SECRET`, `_TOKEN`, `_PASSWORD`, `_PASSPHRASE` or `_KEY` (except `_PUBLIC_KEY`, `_PUBLISHABLE_KEY`), and every `secrets.*` a workflow reads is declared. Rename `ANDROID_KEYSTORE_BASE64` to `ANDROID_KEYSTORE_SECRET`, move the seven non-secret GitHub secrets (Auth0 client IDs and domains, `CLOUDFLARE_ACCOUNT_ID`) to GitHub variables through an `infra-credentials` run, and fail any `kind = "secret"` declaration or `secrets.*` read whose name does not end in the reserved set (Jim, 2026-12-08: no secret may exist outside the set). Decide whether [secret-rotation.md](../../standards/docs/secret-rotation.md) becomes generated from the declarations. Add the naming rule to the [stance](../docs/stance.md). Done when the audit fails a test fixture that declares a `_KEY` as a plain var.
