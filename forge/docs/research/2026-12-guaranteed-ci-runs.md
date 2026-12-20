# Can a rogue agent be held to a real CI run? (2026-12-20)

Jim asked for a second, independent look at the one gap
[forge decision 0016](../decisions/0016-signed-ci-results.md) leaves
open (Jim, 2026-12-20: "I really believe it is possible to ensure a
rogue agent is still beholden to a guaranteed ci run. Maybe if the run
attaches a checksum of the actual binary that ran and the API could
compare checksum to real binaries to ensure that it's all good."). This
note is the research. The decision that uses it is
[forge decision 0017](../decisions/0017-the-gate-starts-the-run-it-trusts.md).

How it was checked: reasoning from how each technique works, the repo's
own gate research ([merge queues compared](2026-12-merge-queues-compared.md),
the [merge gate roadmap](../plans/2026-12-merge-gate-roadmap.md)), and
web searches on 2026-12-20. This session could not open
developers.cloudflare.com, so Cloudflare facts come from search results
over those pages and are marked where a result was thin.

## The short answer

1. **Yes, a rogue agent can be held to a real run. No, not by checking
   anything the agent sends.** Every proof a program makes about itself
   on a machine the agent controls (a checksum, a version, a signature,
   an answer to a challenge) is something the agent can also type. The
   guarantee comes from the other direction: the agent never sends a
   verdict at all. It sends a commit. The gate starts the run itself, on
   a runner the agent can't reach, and reads the verdict from that
   runner.
2. **Jim's checksum idea works once it is turned around.** The API
   doesn't *receive* the checksum of the binary that ran and compare it.
   The API *chooses* the checksum: it starts the pinned image and the
   pinned CLI by digest, so the real binary is the only one that can
   run. The party that launches is the party that measures.
3. **It doesn't have to cost more runs.** We already pay for one trusted
   run per landing, on main, after the fact. Move that run in front of
   the landing, on the exact commit that will land, and let several
   approved changes share it. Then every commit on main has a trusted
   run of its own tree before main moves, and the per-PR forge run goes
   away for every change, not just for 63% of them.
4. **What stays unprovable**, with any design: that reviewed code is
   harmless (passing tests is not safety), that the code under test
   didn't attack the runner from inside (true of forge CI today), and
   that the companies operating the runners are honest.

## Paying for one run, and where lefthook fits

Jim, 2026-12-20 06:47 UTC: "agents are still running it then we are
running it again on runners that cost money. The point is to never
duplicate work in paying for." And 06:48 UTC: "Can't lefthook prevent a
commit from going through? ... in theory every commit is guaranteed to
have gone through lefthook right?"

- **Lefthook guarantees nothing about a session that wants around it.**
  It is a script on the agent's machine: `--no-verify`, `LEFTHOOK=0`,
  deleting the hook or building the commit by hand all skip it.
- **The relay can make it unskippable, not unforgeable.** Every agent
  push goes through the relay, which no session controls. It can refuse
  a push whose head commit has no complete author result. That ends
  skipping. A session can still post a result it typed.
- **The agent's run costs no money; the trusted run is one we already
  pay for.** A trusted run before any deploy stays (standards decision
  0040). The design below makes that run the only paid one: no PR run,
  no re-check run, and the main run is not repeated because the gate
  already ran the same commit. The count for each design is in decision
  0017.

## Two different attackers

The gap in 0016 mixes two cases that need different answers.

| | A rogue **session** | A rogue **commit** |
| --- | --- | --- |
| What it does | Posts a pass for checks it didn't run, or that failed. The diff looks ordinary. | Carries code that makes CI lie from inside the run: a build script that edits the test list, kills the runner, or steals what the runner holds. |
| Where the lie is | Outside the repo, invisible to review. | In the diff, where review and the side-effect guards ([risk plan](../../../risk/docs/plans/2026-12-side-effect-guards.md)) can see it. |
| Exists today? | No. Sessions have no way to write a check result. 0016 tier B creates it. | Yes, on every forge runner, for every CI system. |
| Answer | Remove the power: sessions never write verdicts. | Harden the runner, review changes to CI's own definition (forge decision 0004), and run the suite again on main. |

The first attacker can be removed completely. The second can only be
made harder. The rest of this note keeps them apart.

## What each technique can and can't prove

| Technique | Proves | Doesn't prove | Verdict |
| --- | --- | --- | --- |
| **Binding to commit, tree and base** (0016) | Which code a result is about. The gate reads the objects itself. | That anything ran. | Keep. Already in 0016. |
| **Authenticated posting** (0016 tier B) | Which session sent the result. | That the session is honest. A rogue session has a real token. | Fine for hints, not for verdicts. |
| **Self-reported binary checksum** (0016 tier B) | Nothing against an attacker: the checksum is a field in a payload the attacker writes. It does catch honest mistakes, such as an old CLI. | That the reported binary ran. | Keep as hygiene, never as proof. |
| **Session signature or signing certificate** | Who signed. | Honesty. Any key on the session's machine can be read and used by the session. | Rightly dropped in 0016. |
| **Challenge and response** (the API sends a fresh nonce the run must include) | That the result was made after the challenge. | Honesty. The session can run the real CLI with the nonce, then change `failed` to `passed`. | No gain. |
| **Hidden canary** (the API slips in a check that must fail) | Nothing: the checkout is on the session's machine, so the session can see the canary and report it faithfully while lying about the rest. | | No gain. |
| **Rich evidence** (full logs, per-test timings, coverage data, artifact hashes) | That a lazy fake wasn't typed by hand. Useful for audits after a mismatch. | Honesty. A language model can rewrite a failing log into a passing one, and checking the evidence means running the checks. | Keep the logs for audit. Not a guarantee. |
| **Random re-checks** (0016, 10%) | That a liar is caught 1 time in 10 before merge. | The other 9. And a session is a throwaway identity, so revoking it deters little. A single fake pass reaches main 90% of the time. | Weak as the main defense. Fine as an early-warning sample. |
| **Two independent author runs** (a second session reruns) | That two sessions agree. | Much against prompt injection: both sessions read the same poisoned repo. Costs Claude credits, our scarcest resource. | No. |
| **Zero-knowledge proof of the run** (a zkVM such as RISC Zero or SP1 proves `cargo test` ran) | In theory, exactly what we want: a short proof anyone can check. | Practical today: a prover runs orders of magnitude slower than native code, and a compiler, a linker and a browser test don't fit inside one. | No. Revisit in years, not months. |
| **Remote attestation of the session's machine** (a TEE such as AMD SEV-SNP signs a measurement of what booted) | That measured software runs on real hardware the operator can't tamper with. This is the real version of "checksum of the binary that ran": the CPU, not the program, reports it. | Anything for us today: Claude's cloud sandbox gives us no attestation, and the session is root inside it. | Not available on the author's side. |
| **Attestation on our own runners** | That the runner's operator can't interfere. | Anything about a rogue *agent*: the agent isn't the operator of Cloudflare or GitHub. We found no customer attestation for Cloudflare Containers (thin: searches only, 2026-12-20). | Not needed now. It matters for the third host, below. |
| **The trusted party starts the run** (the gate pushes the commit to a branch only it can write, or starts a Container from a pinned digest, and reads the verdict back) | That the pinned runner ran on that commit, as far as we trust the forge or Cloudflare to run what we start. The session contributes only the commit. | A rogue commit's attack from inside the run. | **Yes. This is the guarantee.** |
| **Test what lands, in batches** (the "not rocket science" rule every merge queue uses) | That the exact commit main moves to passed on a trusted runner. Closes the moved-main gap too. Cost is shared by every change in the batch. | Same as above. | **Yes. This is what makes the guarantee cheap.** |
| **Reproducible builds, two builders** (GitHub and GitLab each build `chores` and the CI image; pin only when the digests match) | That one compromised builder can't slip a bad CLI or image into the pin. | That the source is good. | Yes, later. It is what makes the pinned digest trustworthy. |
| **Append-only ledger with its head in main's history** (each result chained by hash; the gate writes the chain head into the next landing's trailers) | That no one, including someone with database access, rewrote or removed a result later without both forges' main changing. | That a result was true when written. | Yes, later, cheap. Detects tampering, doesn't prevent lies. |
| **Public transparency log** (Sigstore Rekor) | The same, witnessed by a third party. | Same. | No: a new vendor, and it would publish metadata from a private repo. Our two forges already witness each other. |

## Why the checksum has to be chosen, not reported

A program can read its own file and hash it. A patched program can
instead print the hash of the real one. The API on the far side sees
the same bytes either way. Nothing the program says can separate the
two, which is why hardware vendors put the measuring in the CPU and
sign it with a key the software never sees. We don't have that on the
session's machine, and can't get it.

We do have a party that is already trusted to start exact code: the
gate. When the gate starts a run it names the image as
`jimhillr-ci@sha256:...` and the CLI by its pinned hash
(forge decision 0006). The platform that runs it (a forge runner or
Cloudflare Containers) fetches those bytes by digest. So "the API
compares the checksum to the real binaries" becomes true in the only
way it can be: the API hands over the checksum first, and the platform
refuses anything else. The record of the run then carries the digest
the gate chose, not one a runner reported.

## The design this points to

Details and the choice for Jim are in decision 0017. In short:

1. **Sessions send hints, never verdicts.** `chores ci run` still does
   its clean checkout and posts what it found (0016 phases 1 and 2).
   The result is labeled an author hint. It tells the agent and Jim
   early that a change is probably green. It can't move main.
2. **The gate starts the run that counts.** When a change is approved,
   the gate builds the landing commit as it does today, pushes it to a
   `gate/<sha>` branch that only the gate can write, and a trusted
   runner runs the affected projects' checks on it. Green: main is
   fast-forwarded to that same commit on both forges. Red: main doesn't
   move, and the change goes back to its author with the log. This is
   step 3 of "Safe landings without rebases" in the
   [merge gate roadmap](../plans/2026-12-merge-gate-roadmap.md), made
   the rule for every landing instead of only for overlapping changes.
3. **Verdicts are pulled, not pushed.** The gate reads the run's
   conclusion from the party that ran it (the forge's own check
   conclusions for `gate/<sha>`, or the exit status of the Container it
   started). No runner holds a credential that can write a pass.
4. **Approved changes share a run.** Everything approved while a run is
   going joins the next one. The gate stacks their squash commits and
   tests the top; all of them land when it is green. A red batch is
   split (by which projects failed first, then in half) until the
   failing change is alone, so the culprit is found with certainty, not
   with 10% odds.
5. **The main run reuses it.** The run after landing sees the same
   commit id, so every check the gate's run already passed is done. Only
   what the full suite adds (standards decision 0040) still runs before
   a deploy.

### What a rogue session can still do

- Write code that is wrong or harmful and still passes every check.
  Review, the side-effect guards and the reviewer rules are the answer
  to that, not CI.
- Weaken CI in its own diff. The diff is reviewed, and changes to CI's
  definition stay on Jim-only paths (forge decision 0004).
- Post a fake hint and get an approval for a change that then fails the
  gate's run. Cost: one wasted run and one wasted tap. Main never sees
  it. The gate counts it against the author and can stop taking that
  session's changes.
- Ask for many runs. A per-author budget on gate runs bounds it.

### What a rogue commit can still do, and the hardening for it

This risk is the same as on forge CI today. The rules below shrink it.

1. **Nothing worth stealing in the run.** The check job holds no forge
   write token, no deploy token and no token for the results API.
   Verdicts are pulled (point 3), so there is nothing to post with.
2. **The code under test doesn't share a user with what reports.** On
   the Containers seat the supervisor process starts each check as an
   unprivileged user with no outbound network except an allowlist
   (Cloudflare documents `enableInternet = false` with `allowedHosts`
   for Containers; thin: search results only), and the Durable Object
   that started the Container records the exit status. On forge runners
   we rely on the forge's runner to report step results, as today.
3. **Caches are written only from main.** A run on a `gate/` branch or a
   PR reads the shared build cache and never writes it, so a rogue
   commit can't poison the cache a later trusted run reads.
4. **Main runs again.** The full suite before every deploy (decision
   0040) is a second trusted run on a fresh runner.

## The third host

The plan is a self-hosted Forgejo on Flux later (forge decision 0002).
Flux nodes are run by people we don't know, so a CI runner there is in
the same position as an agent's sandbox: it can't be believed on its own
word. That is the place hardware attestation would earn its keep. Until
a Flux node can prove what it booted, treat results from it as hints,
and keep the gate's runs on a forge runner or Cloudflare.

## Post-quantum notes

- Forge OIDC tokens and webhook signatures are classical (RSA, HMAC) and
  set by the vendor. They are checked within minutes of being made, so
  there is nothing for a future quantum computer to harvest. List them
  as classical-only in the cryptography inventory.
- The results ledger is kept for years, so its records and chain heads
  keep the hybrid Ed25519 and ML-DSA-65 countersignature from 0016.
- Git object ids are still SHA-1 (0016 covers this).

## Sources

- Graydon Hoare, [the "not rocket science" rule](https://graydon2.dreamwidth.org/1597.html)
- [Merge queues compared](2026-12-merge-queues-compared.md) (bors,
  Mergify, Zuul batching and bisection)
- [Cloudflare Containers pricing](https://developers.cloudflare.com/containers/platform/pricing/)
  and [outbound traffic](https://developers.cloudflare.com/containers/configuration/outbound-traffic/)
  (search results, 2026-12-20)
- [GitHub OIDC claims](https://docs.github.com/en/actions/concepts/security/openid-connect)
- [in-toto attestation predicates](https://github.com/in-toto/attestation/blob/v1.0.2/spec/predicates)
