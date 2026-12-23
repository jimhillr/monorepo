---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Job engine: off GitHub Actions"
order: 16
added: 2026-12-23
---

Give the job runner a read-only forge token minted for each run, so its checkout still works once the repository is private ([private GitHub plan](../../forge/docs/plans/2026-12-private-github.md), "Where we are (2026-12-23)"). Today [operate/job_runner](../job_runner/README.md) checks out `CHECKOUT_FROM` (the public GitHub URL) with no token, and the Container already takes one: `ContainerAsk.token` is handed to the transport as a credential, never put in a URL, and cut out of every log ([threat OP-003](../docs/threat.toml)).

Add a Workers RPC method on secret management (`jimhillr-secrets`, like `change_event`) that only a bound Worker can call and that mints a GitHub App installation token limited to `contents: read` on `jimhillr/monorepo`, expiring within the step's timeout; bind the runner to it and fill `token` in `Runner::run` (`src/glue.rs`). Check first whether Containers' egress reaches GitHub's git endpoint without the 429s Workers get (secret management's relay fetches from GitLab for that reason); if not, point `CHECKOUT_FROM` at GitLab with a read-only GitLab token instead. Secret management changes need Jim's second approval (decision 0010). Done when a run on a private test repository checks out with a minted token and the token appears in no log.
