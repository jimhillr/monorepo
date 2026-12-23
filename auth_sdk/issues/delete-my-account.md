---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-serve deletion (risk 0004)"
order: 20
added: 2026-12-23
---

Build **Delete my account** for the jimhillr account ([risk decision 0004](../../risk/docs/decisions/0004-self-serve-data-deletion.md), PRIV-201, PRIV-202, PRIV-302). Needs [product_db soft delete](../../product_db/docs/user/README.md#soft-delete). (1) A Dioxus component in `access_ui`: one button on the account page and under **Privacy choices**, one confirm screen saying what goes and when (90 days to undo, **Erase now instead**, export first where the product has one); a sign-in older than an hour signs in again first (Auth0 `max_age=3600`). (2) A delete handler each product registers; deleting from any product calls every product's handler, and the Auth0 user is blocked at once and erased by IaC-owned Management API client only after every product's sweep has erased its rows. (3) Signing in while soft-deleted shows only **Keep my account**. (4) Persona e2e: sign up, delete, sign in to undo, delete again and erase now. Then add the button to Cookbook and Cued once they keep server-side data.
