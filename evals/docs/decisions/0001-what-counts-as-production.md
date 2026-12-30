# 0001. What counts as production for a project with no website

- Status: Accepted (Jim chose "Only what's really in use", 2026-12-26)
- Date: 2026-12-26
- Asked by: Jim, 2026-12-26: every project counts toward the Eval
  coverage light ("All projects, and write requirements")
- Changed by: [0002](0002-two-piles-of-evals.md) (2026-12-29): the one light is
  now two, and neither goes by the 80% line. The rules below still set each
  project's light, badge and eval coverage figure
- Builds on: [the eval engine](../../../standards/docs/decisions/0003-eval-engine.md),
  [operate 0003](../../../operate/docs/decisions/0003-job-engine.md) (the job
  engine), [the off-Actions plan](../../../operate/docs/plans/2026-12-off-github-actions.md)

## Context

The light counts a requirement only when a check passed in production within
the last two days. The only production check that runs today follows a deploy
to a public address, and most projects have none: they are commands, private
Workers, libraries, or rules about the repo itself. They stay at 0%
whatever requirements they have.

## Decision

**Production is the copy people or our systems really use.** A check counts
when it looks at that copy, doing real work, and could fail.

| Kind | Production is | The check | Doesn't count |
| --- | --- | --- | --- |
| **Command** (chores, cost, risk, homer) | The released binary, or the install its user guide gives when there is no release | Once a day, get it the way its users do and run it on real input | A build made for a test |
| **Private Worker** (operate, the account service in auth_sdk) | The deployed Worker | Once a day, over a private binding or from the report it already keeps: did the real work get done? A late or missing report fails | "It answered", or a health page |
| **Library** (access, auth_sdk, feedback, pay, product_db) | A live product built with it | That product's own live check, named in the library's `evals.toml`, when it exercises the promise | A product that doesn't use the library, or a check that never touches the promise |
| **Rules and tooling** (standards, iam, infra, performance, reliability) | `main` as it is, or the live systems the rules are about | Once a day, run the rule on the real thing | A test on made-up files |

For every kind:

- **A project is red until at least one of its requirements is met** by a
  check like these, and every project needs at least one requirement (Jim,
  2026-12-26). `evals check` warns about a project with none (EVL-008).
- **A test in CI is never production evidence.** It says the code can work,
  not that what people use does.
- **Two days without a passing check turns the light amber**, as it does for
  websites now. A site that wasn't deployed for two days turns amber too,
  though nothing is wrong with it, so the daily run below also checks live
  sites and rarely deployed Workers.
- **Nothing in use means nothing to prove.** The project stays at 0%, with
  "not in use yet" as the reason, until it ships.

## What can't be proven

- **Nine of the 45 projects have nothing in use**: account (its service
  still lives in auth_sdk), av4, bogan, cued, gumby, gypsy, luggage,
  starcraft and unwalled. If the other 36 were all perfect the repo would
  reach exactly 80%, the line for green. So until one of the nine ships,
  one missed `must` anywhere keeps the light yellow. That is the honest
  answer, not a bug. (The light said 43 projects when this was
  written because it dropped pane and av4, whose files didn't parse. Such a
  project now counts at 0%, and the audit refuses the file, EVL-009.)
- **Promises that need a key or money**, such as homer looking up a real
  address, stay unproven until a check may use one.
- **Promises about recovery** need a drill. "A backup restores" is proven by
  a restore, not by finding a backup file.
- **"Never" promises** ("no secret is ever logged") are shown true for what
  was checked that day, no more.

## Where the checks run

- **Libraries need nothing new**: the product's check already runs. The
  `used-by` eval kind reads its result.
- **The other three need a daily run.** It goes on our own
  [job runner](../../../operate/job_runner/README.md), not a GitHub
  schedule. Live sites and public Workers are checked there every day
  (2026-12-28), and so are rules, on `main` itself, through the
  [`rule` eval kind](../../../standards/docs/evals.md#rule-evals).
  [Private Workers](../../issues/private-worker-report-evals.md) are next;
  commands also wait for
  [release binaries off GitHub](../../../forge/issues/prebuilt-binaries-off-github.md).

## Options considered

| Option | Cost | Why not |
| --- | --- | --- |
| **Only what's in use counts (chosen here)** | $0 | |
| Count passing tests for projects with no website | $0 | Greener within days, but the light would then say "works for people" about code nobody has run |
| Leave it as it is, public addresses only | $0 | 32 projects can never score, so writing their requirements changes nothing |

## Cost at scale

| Scale | Money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now | $0: about 5 minutes a day on the runner's smallest useful size, some 40 of the 375 included vCPU-minutes (estimate) | Container vCPU-minutes, shared with Bear Down's odds | About 4 PRs, then one small one per project |
| 5x | $0 | The same, about 190 | One small PR per project |
| 100x | About $5 to $10 | Container allowance | Split the run by project |
