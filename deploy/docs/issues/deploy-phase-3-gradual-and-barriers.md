# Phase 3: gradual Workers deploys and barrier-aware rollback

- Epic: deploy
- Phase: 3
- Priority: medium

Deploy Workers at 10% for 5 minutes, with smoke tests and the Workers observability error rate, then at 100%. Read `zdd.json` from each artifact. Never auto-roll back across a rollback barrier: pin and page Jim instead. Record a D1 Time Travel bookmark before every contract migration. Conformance case 11.
