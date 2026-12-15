---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-15
---

Confirm passkey sign-in works live. Auth0 Free includes no MFA factor, so management and guardian sign-ins are protected by a passkey instead (Jim, 2026-12-15: "It appears passkeys are free"). Steps 1 to 4 of the old order are done: sign-in runs on `account.jimhillr.com`; the `Username-Password-Authentication` connection is imported into the `auth0` stack with passkeys on and identifier-first Universal Login (`infra/src/stacks/auth0_passkeys.rs`, guarded by IAC-003 against paid sign-in); auth_sdk 0001 item 1 and sparkhill 0006 item 4 are amended; the user guides say how.

Left to do once the credentials apply of that change has run (it needs Infra Mint to grant `read:connections` and `read:prompts` to infra-read first):

1. Read the apply's plan before it is approved: the `auth0_connection.username_password` update must change only `authentication_methods` and `passkey_options`. Auth0 replaces a connection's options wholesale, so any other option the plan changes means the live value differs from `auth0_passkeys.rs`; set the code to the live value and plan again.
2. After the apply, the next `infra-drift` run shows no drift for the connection and the prompt, and `account.jimhillr.com` asks for the email first and offers **Create a passkey** after a password sign-in.
3. Delete this file.
