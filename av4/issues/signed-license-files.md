---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Port AV4
order: 200
added: 2026-12-24
---

After the port is done and customers are using it (Jim, 2026-12-24: "we can backlog this solution for a release that comes AFTER our port is done and users are using the port"): replace the registration check with signed license files. The app would hold only a public key; the private key would stay in the secrets store and sign each license, so nothing in the shipped program or the repository can make a license. Use a post-quantum or hybrid signature where feasible. Existing customers would need new licenses, so plan how they get them before changing anything. Write it up as a decision first.
