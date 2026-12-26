# operate roadmap

Dates are targets. Cost cap: $0.

| Phase | Target | Outcome | Gate to leave it |
| --- | --- | --- | --- |
| 0. Process | Nov 2026 | The incident process (decision 0001), runbook, record format, and the first postmortem with its follow-ups | Jim approves decision 0001 |
| 1. Watchdog | Dec 2026 | [Operate decision 0002](decisions/0002-observability.md) landed (Dec 2026); the watchdog Worker checks every production URL and each forge; `chores incident` commands | Watchdog runs every 5 minutes; records written by `chores incident` |
| 2. Low pages | Jan 2027 | [Decision 0005](decisions/0005-three-alarm-levels.md): levels beside each check, a push to pane on the phone in working hours, the gate as the first low page. High pages wait until a check needs one | A test page reaches Jim's phone, and he acknowledges it in pane |
| 3. Signals and visibility | Jan 2027 | operate decision 0002's error-spike and free-tier stop rules (GitLab CI minutes included), open incidents in the digest and on pane | Each rule has fired once in a drill |
| 4. Practice | Every quarter | An incident drill from the runbook | The drill's fixes are merged |
