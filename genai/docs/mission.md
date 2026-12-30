# genai mission

Give every AI coding agent vendor one clear set of orchestration, thread-budget, usage-ceiling and handoff rules so multi-agent work stays safe, predictable and within free or budgeted limits.

- **Vendor-agnostic core, thin vendor adapters.** Common rules govern thread counts, usage ceilings, product share, forge writes and clean teardown; each vendor adapter (Claude, Gemini/Antigravity, future vendors) handles only how that tool starts orchestration, reads telemetry, isolates workspaces and manages subagents.
- **Hard stops beat surprise bills.** Any overage flag, quota error or rate-limit rejection immediately stops new thread creation. Paid overages stay off ([cost/AGENTS.md](../../cost/AGENTS.md)).
- **Conservative when blind.** Where a vendor exposes rolling-window telemetry, maximize included credits safely; where it does not, hold a strict ceiling of at most 5 working threads with no blind bursts.
- **Half of agent work builds products.** Every task pick goes through `chores next-task --working` so product-plane work stays at or above 50%.
- **Clean isolation and clean teardown.** A batch of one project's to-dos per thread and PR, one isolated workspace per worker, one forge per PR, clickable links everywhere, and every finished thread is closed and cleaned up.
