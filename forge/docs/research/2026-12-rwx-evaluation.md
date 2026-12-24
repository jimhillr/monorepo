# RWX as our CI: a technical evaluation (2026-12-23)

Jim, 2026-12-23 17:49 UTC: "Have fable do a tech evaluation of RWX ci
solutions. Can we run it on our own hardware in cloudflare? If we use
their managed service what would it cost us? Does it solve the problem of
only running a single CI run ever? Does it simplify our multi-forge
architecture? [...] Ultimately we need to keep our ci/cd costs below
$10/month while maximizing through[put] for our agents."

This note answers those four questions and says what to do instead. It
sits beside the [private GitHub plan](../plans/2026-12-private-github.md)
(runner seats), the [run CI once plan](../plans/2026-12-run-ci-once.md)
and forge decisions [0016](../decisions/0016-signed-ci-results.md) and
[0017](../decisions/0017-the-gate-starts-the-run-it-trusts.md).

How it was checked: RWX's own pricing and documentation pages on
www.rwx.com, read on 2026-12-23 (Jim allowed the host for this session).
No RWX account was made and nothing was run on RWX, so every claim about
behaviour comes from their documentation, not from a test. Our own
volumes come from [the CI minutes research](2026-12-ci-minutes.md) and
[`forge/ci-budgets.toml`](../../ci-budgets.toml) (measured 2026-11-29 to
12-05); this session can't read the GitHub Actions API, so they were not
measured again.

## The short answer

| Question | Answer |
| --- | --- |
| Can we run it on our own hardware in Cloudflare? | **No.** RWX is a hosted service. Its "self-hosted runners" are virtual machines RWX starts in a cloud account you own, on AWS only (other clouds by asking), and the part that schedules runs and holds the cache stays with RWX. Cloudflare is not a target, and we never use AWS. |
| What would the managed service cost? | **About $700 to $1,400 a month at today's volume before its cache helps, and about $40 to $80 a month after our own planned cuts.** $10 buys about 20 hours of its default runner a month. A new account gets a one-time $100 credit, which today's volume would use in under a week. |
| Does it solve "only one CI run ever"? | **Mostly yes for repeated work, no for trust.** Its cache is keyed by a task's command and input files, not by commit or forge, so the same checks on the same files run once and are a cache hit everywhere after: the pull request, the rebase, the other forge, and main. But the first run is on RWX's paid runners, where today an agent's first run is free in its sandbox, and a result started from an agent's machine still can't be the one the gate trusts (decision 0017). |
| Does it simplify the multi-forge architecture? | **Only the CI part.** One run definition can trigger from GitHub, GitLab and Forgejo and report a status to each. The gate, the relay, identical commits on both forges and approvals stay exactly as they are. It adds a vendor that needs a GitHub App on the repository and a Maintainer token on GitLab. |
| Does it fit $10 a month? | **No.** No seat billed by the second fits $10 at our volume, RWX or Cloudflare Containers. What fits is running fewer paid minutes and using compute that costs nothing more: agent sandboxes, public GitHub runners while the repository is public, and later one flat-price box. |

**Recommendation: don't adopt RWX. Put it on the tech radar as Hold,
and copy its best idea,** results reused by the hash of a check's
inputs, which is already
[phase 5 of the run CI once plan](../../issues/ci-results-phase-5-reuse-by-inputs.md).
Moving that to-do up is the cheapest way to get what RWX sells.

## What RWX is

RWX (the product was called Mint at launch) is a hosted CI service from
ReadWriteExecute, Inc. Three things set it apart from GitHub Actions and
GitLab CI:

1. **A graph of tasks with a cache keyed by content.** A run is a set of
   tasks. Each task's cache key comes from its command, environment,
   runner size and the files it reads; a `filter` narrows which files
   count. "If you run the same command on the same set of files, RWX
   will produce a cache hit rather than executing the task again"
   ([caching](https://www.rwx.com/docs/caching)). The key ignores which
   commit, branch or forge asked. RWX does not check that a command is
   deterministic; it caches whatever ran.
2. **Runs start from a machine, not only from a push.** `rwx run
   .rwx/ci.yml` sends the local changes as a patch on top of the newest
   commit the remote already has, and the run happens on RWX's runners
   ([CLI triggers](https://www.rwx.com/docs/cli-triggers)). An agent
   can get a full CI answer without committing or pushing.
3. **It is not tied to one forge.** It takes events from, and reports
   statuses to, GitHub, GitLab, Forgejo (so Codeberg too), Entire and
   Grok Origin ([status checks](https://www.rwx.com/docs/status-checks)).

It also has what we'd expect: runs started by an API call or webhook,
cron schedules, pools that queue or cancel runs, vaults for secrets with
approvals, tokens for signing in to clouds without stored keys, and
daily and monthly spend limits that block new runs
([pricing](https://www.rwx.com/docs/pricing)).

## Question 1: can it run on our own hardware in Cloudflare?

No, on three counts.

- **RWX can't be self-hosted.** "RWX is a hosted CI service"
  ([getting started](https://www.rwx.com/docs/getting-started)). There
  is no server to install.
- **Self-hosted runners move only the task, and only to AWS.** "Only
  task execution moves into your account; the orchestration and data
  planes still live in RWX." "RWX supports self-hosted runners on AWS.
  To enable them, or to discuss support for other clouds, contact us."
  The feature is off until RWX turns it on for an account
  ([self-hosted runners](https://www.rwx.com/docs/self-hosted),
  [runner](https://www.rwx.com/docs/runner)). RWX starts and stops the
  machines itself with credentials you grant, so it needs a cloud whose
  API makes virtual machines. Cloudflare Containers is not that, and
  RWX's own published modules cover AWS, Google Cloud and Azure only.
- **Our rules rule out what is left.** We never use AWS or Azure, and
  the price of self-hosted runners is not published.

RWX's own service runs on AWS in the United States, with Cloudflare in
front ([subprocessors](https://www.rwx.com/docs/security/subprocessors)).
Our source and CI logs would sit there.

## Question 2: what would the managed service cost?

### The price list

| Item | Price |
| --- | --- |
| Compute, general purpose (4 GB a vCPU) | $0.00007 a vCPU-second, billed by the second, one minute minimum for each runner size in a run |
| Default runner (2 vCPU, 8 GB, 50 GB disk) | $0.0084 a minute, $0.50 an hour |
| 4 vCPU, 16 GB (the size of a public GitHub runner) | $0.0168 a minute, $1.01 an hour |
| Cache | 100 GB free, plus 2 GB for each compute hour; kept 7 days; more at $0.00164 a GB a day |
| Artifacts | 10 GB free; more at $0.00164 a GB a day |
| Data out | 25 GB a month free; more at $0.15 a GB |
| Seats, runs, parallel jobs | No charge and no limit |
| New account | $100 credit, once. Open source projects can ask for more |

There is no free monthly allowance. For scale, Cloudflare Containers
charges $0.00002 a vCPU-second while the CPU is busy plus $0.0000025 a
GiB-second of memory, about $0.00003 a vCPU-second at the same 4 GB a
vCPU: RWX costs a little over twice as much for the same second.

### What $10 buys

$10 is 142,857 vCPU-seconds: **about 1,190 minutes of the default
runner a month, or 39 minutes a day.** We land 30 to 40 changes a day,
so that is about one minute of a 2 vCPU runner for each change, with
nothing left for main, deploys or nightly runs. Compiling one changed
Rust project and running its tests takes several times that.

### What our volume would cost

| Volume | Runner minutes a month | RWX a month |
| --- | --- | --- |
| Today, uncut (122,000 billed minutes; about a third is GitHub rounding each job up) | about 81,000 | about $700 on 2 vCPU runners, $1,400 on 4 vCPU |
| Today with nine tasks in ten a cache hit | about 8,100 | about $70 to $140 |
| After the plan's phase 2 (ready changes only, 13 a day, 5 minutes each, prebuilt tools) | about 4,500 | about $40 to $80 |
| What $10 allows | 1,190 on 2 vCPU | $10 |

To fit $10 at today's volume the cache would have to remove about 98.5%
of the work. It won't for us: a content-keyed cache re-runs a task from
scratch when any file it reads changes, and every change touches at
least one Rust project that then compiles and tests. RWX's answer for
compilers is a "tool cache" that restores the last build's files, but it
is rebuilt at least every 48 hours and written only from protected
branches ([tool caches](https://www.rwx.com/docs/tool-caches)).

At 5x the projects with the same share of changes, multiply the rows by
about five; the Hold verdict only gets firmer.

## Question 3: does it solve "only one CI run ever"?

There are two readings of the question.

### One run for each change

This is forge decisions 0016 and 0017 and the
[run CI once plan](../plans/2026-12-run-ci-once.md). RWX's cache gets
close for repeated work, by a different road than our signed results:

| Where the same checks would run again | On RWX |
| --- | --- |
| The pull request, after the agent already ran `rwx run` on the same files | Cache hit |
| A rebase that doesn't change a task's input files | Cache hit for that task |
| The same commit on the second forge | Cache hit |
| Main after the landing, when main's files equal what was tested | Cache hit. If main moved, only tasks whose inputs changed run |
| A run the gate starts on the landing commit (decision 0017) | Cache hit for everything already run on the same files |

So RWX makes decision 0017 cheap: the gate could start its own trusted
run, and it would cost little when an agent has already paid for the
same work. That is the real appeal.

What it doesn't solve:

- **It moves free work to paid work.** Today the first run is lefthook
  in the agent's sandbox, which costs no money for each minute; Jim's
  rule is "never duplicate work in paying for" (decision 0017). On RWX
  the first run is on their runners, and it is the expensive one.
- **Trust is unchanged.** A run started with `rwx run` takes its task
  list from the agent's patch, so an agent can still edit what "CI"
  means. Only a run the gate starts from main's definition counts,
  which is decision 0017 either way.
- **Cache hits depend on how the tasks are cut.** One task that runs
  `mise run //:pr-ci` over the whole repository has one key and misses
  on every change. To get the hits we would have to describe every
  project's checks and input files in RWX's own YAML, generated from
  our project list. That is the lock-in.
- **Whether a cache hit is fully free is not documented.** The one
  minute minimum for each runner size in a run may still apply. Not
  verified.

### No waiting in a line

On 2026-12-23 deploys waited behind GitHub Free's limit of 20 jobs at
once. RWX has no limit on parallel runs or tasks, so it would remove
that queue. So would any seat of our own, and so does starting fewer
jobs for each run.

## Question 4: does it simplify the multi-forge architecture?

| Part of our design | With RWX |
| --- | --- |
| CI defined twice (`.github/workflows/`, `.gitlab-ci.yml`) | **Simpler.** One `.rwx/` definition with a trigger block for each forge, Forgejo included |
| Forge minute limits (GitHub 2,000 private, GitLab 400) | **Gone.** No forge runner is used, which also unblocks a private GitHub repository |
| One status on whichever forge holds the change | **Covered.** RWX posts a commit status to each forge; the gate would read `RWX: CI` instead of `CI result` |
| The gate as the only writer of main, identical commits on both forges | **No change.** RWX doesn't land anything |
| The relay, machine identities, approvals | **No change** |
| The results ledger and what the gate trusts (0016, 0017) | **No change.** RWX's cache removes repeat work but is not our record of who ran what |
| Deploys, scheduled jobs | **No change wanted.** They are moving to our own job engine on Cloudflare (operate decision 0003) |

What it adds:

- **A new vendor holding forge access.** GitHub needs the RWX GitHub
  App on the repository, approved by a person in a browser. GitLab
  needs a token "with Maintainer privileges and the api, self_rotate,
  and read_repository scopes"
  ([GitLab quickstart](https://www.rwx.com/docs/getting-started/gitlab)).
  A Maintainer token with `api` scope is far more than a status poster
  should hold, and on GitLab Free it would be a bot user's personal
  token.
- **A second CI language.** Our design principle is "every step is a
  prebuilt binary" behind one runner port with seats we can switch
  (private GitHub plan). RWX fits as one more seat only if we use it as
  a plain machine, which gives up its cache. Using its cache means
  writing our checks in its task format.
- **The vendor standard isn't met.** A domain that depends on SaaS is
  designed for two SaaS vendors and one self-hosted. RWX has no
  self-hosted form.
- **Egress.** CI runners deny egress by default (forge decision 0020).
  RWX's documentation describes no way to restrict what a task can
  reach on their runners. Not verified.

## What fits $10 a month

The constraint is money for each second of compute. So the answer is to
buy almost none of it:

1. **Keep the first run where it is free.** Agent sandboxes already run
   the checks through lefthook, inside the AI budget.
2. **Reuse results by the hash of a check's inputs**
   ([to-do](../../issues/ci-results-phase-5-reuse-by-inputs.md)). This
   is RWX's cache, built on our own results API, and it works for runs
   from any seat including a sandbox.
3. **One trusted run for each landing, started by the gate, in batches**
   (decision 0017,
   [gate-started runs](../../issues/ci-results-gate-started-runs.md),
   [batched runs](../../issues/ci-results-batched-gate-runs.md)).
4. **While the repository is public, public GitHub runners cost $0.**
   The limit there is 20 jobs at once, so fold small jobs into one and
   cancel runs a newer push replaced.
5. **When the repository goes private, a flat-price box beats any meter
   at our volume.** One small rented server running the job runner is
   the "third seat" already in the plan (about $15 to $30 a month on
   Flux there; cheaper boxes exist and were not priced here). A box
   with 4 vCPUs gives about 170,000 vCPU-minutes a month for one fixed
   price, against 2,381 for $10 on RWX.

## If Jim wants a trial anyway

A trial would cost $0: the $100 credit covers it, and a monthly spend
limit of $1 past the credit caps it. It needs Jim to make the account
and approve the GitHub App, so it would be a human task with a runbook.
Point one project's checks at RWX for a week (Bear Down's, since it
changes most) and record the cache hit rate and the cost for each
change. The result is worth having only if it could reach the 98.5% the
budget needs, and the reasoning above says it can't, so this note
doesn't recommend it.

## Thin spots

- Nothing was run on RWX. Cache hit rates for our repository are
  reasoned, not measured.
- Whether cache hits bill the one minute minimum, whether runners can
  restrict egress, and the exact permissions of the RWX GitHub App were
  not found in the pages read.
- Prices for self-hosted runners and for a cheaper flat-price box were
  not checked.
- Our volume numbers are from 2026-11-29 to 12-05; CI budgets were
  raised on 2026-12-23, so today's real volume is likely higher.
