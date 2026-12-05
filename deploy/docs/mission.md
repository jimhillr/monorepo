# deploy mission

Put exactly the right version of every jimhillr service live, one change at a time, and make every change easy to undo.

- **One order.** The gate's landed-commit number (`seq`) decides order. A target never goes backwards except by a recorded rollback.
- **One deploy at a time per target**, from any number of forges, through leases that expire on their own.
- **CI on each forge, CD in one place** (Jim, 2026-11-28). CD runs on Cloudflare Free (Durable Objects and Workflows). Only the rare OpenTofu runs borrow the primary forge's free runner, under CD's lease. No forge holds the app deploy token.
- **A hard cap of $0.** No payment method anywhere. Over a free limit, work fails and pages Jim instead of billing.
- **Undo is fast and sticks.** Rollback re-points a target to a stored artifact and pins it until Jim unpins.
