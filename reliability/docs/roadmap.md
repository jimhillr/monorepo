# reliability roadmap

Dates are targets. Money: $0 through phase 5. The detail and the cost are in the [plan](plans/2026-11-vendor-seats-and-uptime.md).

| Phase | Target | Outcome | Gate to leave it |
| --- | --- | --- | --- |
| 0. Rules | Nov 2026 | The domain, the vendor standard, the register and the uptime rules | Jim accepts decision 0002 |
| 1. Register and classes | Dec 2026 | `chores vendors check` in the audit; every project has a reliability class | Every project has a class the check accepts |
| 2. Measure | Dec 2026 | Probes from two vendors; uptime against targets in pane | A month of uptime numbers for every deployed service |
| 3. Static hosting second seat | Jan 2027 | DNS research written up; one site served from a second seat in a sandbox | The seat passes its conformance suite |
| 4. Switches in pane | Jan to Feb 2027 | A Vendors page, then switches for static hosting | A drill switches a sandbox site between seats from pane |
| 5. Ports | Spring 2027 | Sign-in from more than one issuer; one portable service; data access through `luggage` | Each port has a conformance suite two adapters pass |
| 6. Self-hosted seats ready | Spring 2027 | Static sites, backups, probes and Forgejo ready on FluxCloud, off | Each passes a quarterly drill |
| 7. Our own nodes | Years 1 to 3 | Self-hosted seats for sign-in, data and secrets | Forge decision 0002's trigger |
