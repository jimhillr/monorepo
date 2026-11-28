# forge user guide

This is for Jim and any human collaborator.

## Where the code lives

Until phase 3, GitHub (`jimhillr/monorepo`) is the primary, and GitLab (`jimhillr/monorepo`) is a standby mirror. After phase 3, each stream of work has a home host. Every host holds the same main, which only the merge gate writes.

## Reviewing and merging

- Phases 0 and 1: review on whichever host the PR or MR is on. On GitLab, only you can merge to main.
- Phase 2 and later: approve with a signed approval. The gate merges and mirrors, and its status must be green on every host.

## If a host goes down

Follow the failover runbook in decision 0001. Freeze agent work, check the last mirrored SHA, move that stream to the next host in the order (third host, then GitHub, then GitLab), and update the cloud environment secrets and network allow list.

## Backups

Main is mirrored on every merge. The nightly encrypted backup of the full forge, including PR discussion, goes to a locked R2 bucket that nobody can delete from during the lock period.

## Conformance

`forge conformance` proves a host enforces decision 0001's rules by trying to break them on a throwaway test repo. It runs weekly per host and after every gate or CI change, and a host that fails a required case can't be the primary.

```bash
cd forge
cargo run --quiet -- conformance --host gitlab-sandbox --report   # writes conformance-gitlab-sandbox.json
cargo run --quiet -- conformance --host gitlab-monorepo --push-only   # cases 1 and 2 only, no MRs: for a real repo
cargo run --quiet -- hosts                                         # the hosts in hosts.toml
```

It needs the host's agent token in the environment variable `hosts.toml` names (`GITLAB_FORGE_SANDBOX_TOKEN` for the sandbox). The token never goes in a URL, an argument or a file. A run makes about 26 writes, under the 150 an hour budget, and stops all writes on a rate-limit answer. It closes its test MRs and deletes their branches at the end (`--keep` leaves them open). Exit 0 means every required case passed, 1 means one didn't, 2 is an error.

| Case | How it's tested |
| --- | --- |
| 1 Direct push refused, only owners push or merge | Reads main's protection and the members, then pushes a fast-forward commit to main. An auth or network error never counts as a refusal. |
| 2 Force push refused | Reads the force-push setting, then force-pushes an unrelated commit to main. |
| 3 Red CI blocks the merge | An MR with `conformance/red`, which fails the `ci` job. |
| 4 Missing gate blocks the merge | A control MR where every job passes except `jimhillr-gate`, which fails closed with no gate approval. A second MR deletes the gate from its own CI file, and the gate must still run. A third push sets a pipeline variable with a push option, and the variable must not reach a job (refusing to start the pipeline also counts). |
| 5 Protected paths need a signed approval | Blocked until the gate exists. |
| 6 Fake secret caught | An MR with a fresh fake key and private-key block. gitleaks must fail on it and pass on the control MR. |
| 7 Vulnerable dependency caught | An MR with `requests==2.19.1`. osv-scanner must fail on it and pass on the control MR. |
| 8 to 10 | Need a second host, and secrets.toml for 10. |
| 11 CI hasn't drifted | The CI file the host runs equals `conformance/gitlab-ci.yml`, later the `chores forge render` output. |

Cases 3, 4, 6 and 7 also need the MR to show as blocked by CI for anyone, not just for the agent. The owner-only settings that make that true on GitLab are in [forge-sandbox-merge-settings.md](../issues/human/forge-sandbox-merge-settings.md), and the report repeats each one under `owner_steps`.
