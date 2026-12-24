# Risk domain decisions

Decisions owned by the risk domain (end users' privacy, data, accounts,
identity and security), kept here rather than in `standards/` so the
domain owns them. Repo-wide standards link to them.

| # | Decision | Status |
| --- | --- | --- |
| [0001](0001-bug-bounty-program.md) | A self-run bug bounty: public policy, safe harbor, and 1% of revenue shared for 12 months by each fixed risk report (regular bugs unpaid) | Accepted |
| [0002](0002-post-quantum-cryptography.md) | Post-quantum cryptography wherever feasible, backed by a software bill of materials and a cryptography inventory | Proposed |
| [0003](0003-just-in-time-zero-trust-access.md) | Just-in-time, zero trust access to every live system, and agents change live systems only through IaC (break-glass the one exception) | Proposed |
| [0004](0004-self-serve-data-deletion.md) | Every privacy promise is a feature: one-tap Delete my account, 90 days to undo, then erased; backups never bring data back; privacy@ answers itself | Proposed |
| [0005](0005-privacy-requests-are-self-service.md) | Every privacy request has a button in its product; mail to a product's privacy address gets one answer that is also the identity check; a person sees only what automation can't finish, in the product's Admin inbox; pane shows a count; a regular test of the whole workflow per product | Proposed |
