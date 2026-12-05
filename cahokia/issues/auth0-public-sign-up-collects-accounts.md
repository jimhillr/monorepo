---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Login on the live site goes to the shared Auth0 tenant's Universal Login page. Auth0's database connection allows sign-up by default, and nothing in the repo turns it off (`infra` manages only the two applications, not connections), so anyone can create an account (an email address and a password) for a sign-in that does nothing yet ('Signing in doesn't change anything yet', `docs/user/README.md`). That is personal data we hold with no purpose, no privacy notice, no way for the person to delete it, and a credential-stuffing target. First read the tenant's connections and their `disable_signup` setting with the read-only infra app. Then, through `infra` (decision 0007: an `auth0_connection` resource, or the connection's enabled clients), turn off public sign-up for Cahokia until a family's own tree can be stored, and add a short privacy note to the user guide saying what Auth0 keeps and how to ask for an account to be deleted. If the tenant also has breached-password detection or brute-force protection off, turn those on in the same change (both free). Found by the [risk audit 2026-11-29](../docs/audits/2026-11-29-cahokia-risk.md).
