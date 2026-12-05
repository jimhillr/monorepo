# Business case: owning hardware that runs Flux nodes

- Status: Accepted (Jim, 2026-11-28 18:09 UTC: "No, re-check at triggers". No hardware or FLUX bought; stay on FluxCloud shared compute paid in USD)
- Moved here from project files by the memory harvest, 2026-11-29
- Related: forge decision 0002 (Flux now, own nodes in years 1 to 3, Oxide in years 3 to 10), money decision 0016 (EIN and separate account), the ledger rules, the cost-at-scale rule
- Legend: **[S]** sourced fact, **[E]** our estimate. Sources are at the end.

## Verdict

**Not worth it today, for either use.** At today's FLUX price (about $0.05) no scenario makes money, and the one closest to breaking even (a single low-power Nimbus box at home) earns about $8 a month while putting about $630 of collateral at the mercy of a token that fell 76% in the past year.

- **As a business:** node rewards are paid in FLUX, so revenue is a bet on the FLUX price. A colo node needs about 6x today's price to break even, and an Oxide rack about 7x. App-hosting revenue for operators is small and undocumented.
- **For self-hosting:** our hosting bill on FluxCloud is $5 to $8 a month now. Owning hardware only beats renting at about 100x projects, and only on home power.
- **Recommendation:** keep decision 0002 step 1 (rent FluxCloud shared compute, pay in USD). Don't buy hardware or FLUX now. Re-run this model when a trigger below fires. If Jim wants hands-on learning, a single Nimbus node at home is the cheapest way to learn, at about $1,000 all-in with about $630 of it in FLUX.

## How Flux pays node operators

| Item | Value | |
| --- | --- | --- |
| Block time | 30 seconds, so about 87,600 blocks a month | [S] docs |
| Block reward | 12.6 FLUX since block 3,071,200 (26 Oct 2026): Stratus 8.1, Nimbus 3.15, Cumulus 0.9, Foundation 0.45 | [S] reduction post |
| Schedule | Falls 10% every ~1 year (1,051,200 blocks): about 11.34 in Oct 2027, 8.27 in Oct 2030, 4.88 in Oct 2035 | [S] reduction post |
| Payout | One node per tier per block, so each tier's reward is shared across that tier's nodes | [S] runonflux.com/fluxnodes |
| Active nodes (31 Oct 2026) | Cumulus 3,391, Nimbus 1,699, Stratus 1,822, total 6,912 | [S] Flux in Numbers, Nov 2026 |
| Uptime | About 97% (about 22 hours down a month). Nodes below threshold are deactivated. | [S] docs |
| App-hosting revenue | ArcaneOS nodes only. From 1 Jul 2027 (block 3,787,502), 20% of every app payment goes to an operator pool, spread over 30 days. Total FluxCloud revenue isn't published. | [S] reduction post, docs |
| Parallel assets | Up to 10 extra assets, each worth 10% of the node reward, claimed by hand in Zelcore. Thin markets, so we count them as $0. | [S] reduction post, [E] value |
| FLUX price | $0.0506, market cap $21.5M, 24h volume $1.29M (about 2026-11-28). 1 year change about -76% (from about $0.27). All-time high $4.17 (Dec 2021). | [S] CoinStats, CryptoSlate |

### Tiers and what each node earns now

FLUX per node per month = tier reward x 87,600 / tier node count. **[E]** derived from the sourced numbers.

| Tier | Collateral | Collateral in USD | Minimum hardware | FLUX a month | USD a month at $0.05 | Yield on collateral |
| --- | --- | --- | --- | --- | --- | --- |
| Cumulus | 1,000 | $51 | 2c/4t, 8 GB, 220 GB, 25 Mbit/s | 23 | $1.16 | 28% a year in FLUX |
| Nimbus | 12,500 | $633 | 4c/8t, 32 GB, 440 GB, 50 Mbit/s | 162 | $8.12 | 16% a year in FLUX |
| Stratus | 40,000 | $2,024 | 8c/16t, 64 GB, 880 GB, 100 Mbit/s | 389 | $19.47 | 12% a year in FLUX |

All tiers need a public IP and must pass benchmarks (DWS disk speed of 180, 400 and 800 MB/s, eps_multithread of 240, 640 and 1,520), which rules out a lot of old used servers. **[S]** docs, depinrun. Rewards per node fall if more nodes join, and fall 10% a year on schedule. A higher FLUX price tends to bring more nodes, so the upside in the table below is optimistic.

## Scenarios

All monthly costs are **[E]**: hardware written off over 4 years (Oxide over 5), home power at $0.17/kWh, colo prices from typical US retail colo. RAM prices rose sharply in 2025 and 2026, so hardware could cost more.

| Scenario | Hardware | Collateral (FLUX / USD) | Monthly cost | FLUX a month | Net a month at $0.05 | Break-even FLUX price |
| --- | --- | --- | --- | --- | --- | --- |
| 1. One Nimbus at home | Used mini PC, 8 threads, 32 GB, 1 TB NVMe, ~20 W: about $400 | 12,500 / $633 | $11 ($8 hardware, $3 power) | 162 | **-$3** | $0.07 |
| 2. One Stratus at home | New Ryzen 8-core, 64 GB DDR5, 1 TB NVMe, UPS, ~90 W: about $1,300 | 40,000 / $2,024 | $41 ($27 hardware, $11 power, $3 UPS) | 389 | **-$22** | $0.11 |
| 3. One Stratus in colo | Same box in 1U: about $1,300 | 40,000 / $2,024 | $117 ($27 hardware, ~$90 for 1U, power and IP) | 389 | **-$98** | $0.30 |
| 4. Small rack: 10 Stratus in colo | 10 x $1,300 = $13,000 | 400,000 / $20,240 | $771 ($271 hardware, ~$450 quarter rack, ~$50 remote hands) | 3,894 | **-$576** | $0.20 |
| 5. Oxide half rack: ~120 Stratus VMs | ~$600k to $1M, so ~$750k (no public price) | 4.8M / $243k (1.1% of all FLUX) | $16,000 ($12,500 hardware, ~$3,500 colo at ~8 kW) | 46,700 | **-$13,700** | $0.34 |

Notes:
- **Payback:** at today's price no scenario pays back, because each one loses money every month. At $0.10, scenario 1 pays its hardware back in about 2.5 years. Scenario 2 needs about $0.25 for a 16 month payback.
- **Collateral risk dominates.** In scenario 1, a 50% fall in FLUX loses $316 of collateral, which is about 3 years of rewards. The collateral is a FLUX holding, not a cost, and its value swings more than the rewards do.
- **Oxide:** a half rack (1,024 cores, 16 TiB RAM) is reportedly the smallest SKU, at around $600k in 2023 and likely more now. **[S]** HN commenters, not Oxide. Buying 4.8M FLUX ($243k) is about a fifth of a day's total trading volume, on a $21.5M market cap, so it would likely move the price. 120 extra Stratus nodes would add about 7% to the tier and cut every Stratus node's reward, including ours. It would also need 120 public IPs. Flux on Oxide only makes sense as a way to sell spare capacity on a rack we bought for our own workloads (decision 0002's year 3 trigger: about $20k a month of cloud spend).
- **Hands:** Jim works only in the cloud. Home hardware needs someone to reboot it. Colo remote hands are about $100 to $150 an hour **[E]**.

### Sensitivity to the FLUX price (net USD a month, excluding collateral gains or losses)

| FLUX price | 1 Nimbus home | 1 Stratus home | 1 Stratus colo | 10 Stratus colo | Oxide half rack |
| --- | --- | --- | --- | --- | --- |
| $0.025 (-50%) | -$7 | -$31 | -$107 | -$674 | -$14,800 |
| **$0.05 (now)** | **-$3** | **-$22** | **-$98** | **-$576** | **-$13,700** |
| $0.10 (2x) | +$5 | -$2 | -$78 | -$382 | -$11,300 |
| $0.25 (5x) | +$30 | +$56 | -$20 | +$202 | -$4,300 |
| $0.50 (10x) | +$70 | +$154 | +$78 | +$1,176 | +$7,400 |
| $1.00 (20x) | +$151 | +$348 | +$272 | +$3,123 | +$30,700 |

These assume today's node counts and today's reward. With the 10% yearly cut, the 4-year average reward is about 86% of today's. FLUX was about $0.27 a year ago, so even last year's price would only have made scenarios 1, 2 and 4 profitable.

## Self-hosting our own projects (cost-at-scale rule)

Our need, from decision 0002: Forgejo, a runner and later services. Now is 27 projects, 5x is 135 and 100x is 2,700. Renting on FluxCloud includes 3 replicas on independent nodes. Owning one box gives one copy.

| Scale | Rent: FluxCloud shared | Own: our hardware | Winner |
| --- | --- | --- | --- |
| Now (27 projects) | $5 to $8 a month [S/E, decision 0002] | $11 a month (scenario 1) plus $633 collateral if it runs Flux | Rent |
| 5x (135 projects) | $15 to $30 a month [E] | $11 to $41 a month (scenario 1 or 2) | About even, and rent keeps 3 replicas |
| 100x (2,700 projects) | $60 to $150 a month [E] | $41 at home or $117 in colo (scenario 2 or 3), plus off-site replicas | Own, at home only, by about $20 to $100 a month |

Owning a FluxNode doesn't make our own apps free. Apps on our node still pay FluxCloud prices to the network, and our node earns only its tier share. We found no doc saying operators can host their own apps without paying. **[E]**, unverified. To self-host for free you'd run our services directly on the box, outside Flux, which is a plain home server, not a Flux business.

For comparison, a full Stratus box rented at FluxCloud list prices would bill about $62 a month (8 cores, 64 GB, 880 GB). **[E]** from the price list in decision 0002. That's the most a fully used node could earn from apps. With about 2,300 apps across 6,900 nodes, real use is far lower.

## Taxes and accounting

Not tax advice. A CPA should confirm before any purchase.

- **Separate company.** Run it as its own product with its own ledger section, under the EIN and separate account from money decision 0016. Every cent goes to the `flux-business` project, per Jim's GAAP rule.
- **Collateral** is a crypto asset bought with USD. The ledger records actual USD paid (for example Dr Crypto assets, FLUX / Cr Cash). Under US GAAP (FASB ASU 2023-08) crypto assets are carried at fair value with changes in net income, so a price move is a gain or loss each period. That's accounting only, and it doesn't break Jim's "actual spend only" ledger rule, because the purchase is the spend.
- **Rewards** are ordinary income at their USD value on the day received (IRS Rev. Rul. 2023-14, for staking rewards). Selling them later is a capital gain or loss from that value. Because the business is run for profit, self-employment tax may also apply.
- **Hardware** is a fixed asset, depreciated (US computers are 5-year MACRS property, or expensed under Section 179). Power, colo and remote hands are operating costs. Home power needs a metered or reasonable split.
- **Owed to Jim.** Until the company has its own accounts, Jim pays, and the ledger records it as owed back to him. The 1% salary and 1% for the Planet rules would apply to node and hosting revenue.
- **Wallet keys.** Collateral sits in a wallet. The seed phrase needs the account-recovery runbook (decision 0030) and is never stored in git or tf state.

## Triggers to re-run this model

Re-run if any one holds:
- FLUX stays above **$0.10** for 90 days (scenario 1 profits), or above **$0.25** (scenario 2 and the small rack profit).
- Our FluxCloud bill passes **$100 a month** (decision 0002's own-nodes trigger).
- Flux publishes FluxCloud revenue and the operator pool after July 2027 adds at least **$10 a month per node**.
- We buy hardware for our own workloads anyway (the Oxide trigger at about $20k a month of cloud spend), so Flux only sells spare capacity.

## Downsides

- **Token price:** FLUX is down 76% in a year, with $1.3M a day of trading. Both rewards and collateral are FLUX.
- **Network rules change:** collateral, tiers, benchmarks and the reward split have all changed before (PoUW v2 in Oct 2025, the eps_multithread benchmark in 2026). Hardware bought to today's spec may fail a later benchmark.
- **Dilution:** more nodes mean smaller rewards per node.
- **Uptime:** 97% leaves about 22 hours a month. A home ISP or power cut can deactivate the node and restart the one-month wait for app-revenue eligibility.
- **Data:** third parties' apps run on our hardware. Keep it on its own network, away from anything holding our secrets.
- **Vendors:** no Azure or AWS anywhere. A colo would be a new vendor needing Jim's approval.

## Sources

- Flux docs, What are FluxNodes (tiers, hardware, uptime, ArcaneOS share): https://docs.runonflux.com/fluxnodes/what-are-fluxnodes/
- RunOnFlux, FluxNodes (reward split, benchmarks): https://runonflux.com/fluxnodes/
- RunOnFlux, The first annual block reward reduction (24 Oct 2026, updated 26 Oct 2026): https://runonflux.com/first-annual-block-reward-reduction
- RunOnFlux, Flux in Numbers, November 2026 (node and app counts on 31 Oct 2026): https://runonflux.com/flux-in-numbers-november-2026
- RunOnFlux, Flux in Numbers, October 2026: https://runonflux.com/flux-in-numbers-october-2026
- RunOnFlux, Progressive Node Rewards (Apr 2025, eligibility rules, now partly outdated): https://runonflux.com/introducing-fluxcloud-progressive-node-rewards/
- depinrun, FluxNode Operator Guide 2026 (29 Apr 2026, benchmarks, Cumulus earnings): https://www.depinrun.com/guides/fluxnode-operator-guide
- CoinStats, FLUX price (about 2026-11-28): https://coinstats.app/coins/zelcash/
- CryptoSlate, FLUX (2 Jun 2026, 1-year change and all-time high): https://cryptoslate.com/coins/zelcash-flux/
- SiliconANGLE, Oxide raises $445M (9 Oct 2026, sled specs): https://www.siliconangle.com/2026/10/09/oxide-computer-raises-445m-to-step-up-data-center-rack-production
- The Register, What's next for Oxide (13 Feb 2026, 15 kW rack): https://www.theregister.com/2026/02/13/whats_next_for_oxide_computer/
- Hacker News thread on Oxide's raise (commenter price estimates, not Oxide's): https://hn.nuxt.dev/item/49174407
- Forge decision 0002 (FluxCloud prices, our hosting cost): /mnt/project-files/forge/tree/docs/decisions/0002-hosting-direction-flux-oxide.md
- IRS Revenue Ruling 2023-14 (staking rewards are income when received) and FASB ASU 2023-08 (crypto assets at fair value), cited from memory, not fetched.
