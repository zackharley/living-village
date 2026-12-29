# M63 · Who pays when nobody buys boards?

At 10:07 on the first morning in village 53, Thomas gave John (46) permission to use the plane. John made two boards. In the experiment where outside buyers refused boards, the market stock rose from 500 to 502. John went from zero coins to two. The village treasury fell from 26,572 coins to 26,570. Look for turn 109378 in the replay below.

## Why the workshop kept running

The treasury pays workers across trades. It checks for two coins before a shift. A carpenter can still get paid when nobody wants boards. The market keeps goods above the usual storage target with no spoilage or storage cost.

| Village 53 after 90 days | Boards made | Sold abroad | Treasury | Bread affordability gaps |
|---|---:|---:|---:|---:|
| Ordinary | 1,676 | 1,676 | 79,433 | 982 |
| Up to 50 boards a week | 1,676 | 650 | 78,407 | 982 |
| No board buyers | 1,676 | 0 | 77,757 | 982 |
| All outside trade closed | 1,362 | 0 | 0 | 1,927 |

In the last run the treasury was already empty at the day 60 check. At day 90 the market held 24,313 loaves. Over 90 days we counted 1,927 hourly observations of living NPCs with hunger at least 110, no bread in hand and too little money to buy a stocked loaf. A single person can contribute many checks. Pantry access and help are still possible. Villages 7 and 44 recorded zero such gaps under closure despite ending with zero and one treasury coins respectively. These are three cases, not a population estimate.

## What crossed the boundary?

[The study](../examples/boundary.rs) starts from the ordinary playable opening after 180 days of history. The player stays idle. The first four cases change only external trade. The other three begin with zero tools on the stall. This is a separate starting condition, so compare those three to one another. Every hour the treasury attempts to refill to 50 tools at two coins each. Outside suppliers offer none, five per week or unlimited quantities. Village 53 imported zero, five and 47 respectively. Local production can fill the same stall.

[Offer](../src/boundary.rs) sets the unit price in whole coins, allowance, first eligible minute and optional exclusive end. A zero allowance closes that side, None removes the quantity limit. A zero period gives one lifetime allowance. Otherwise unused units expire at each period boundary counted from the start. Competing orders consume the same quota in scheduler order. Unconfigured buyers follow ordinary rules. An explicit bread supplier replaces the emergency relief import channel. Imports require an explicit restock order and sufficient treasury funds. Experiment settings never give villagers new information.

The market offers at least one unit of a fresh batch, or enough to clear overflow, limited to that batch. Refused units remain local and are never automatically offered again. The experiment does not model merchant budgets, hauling time, back orders, production costs for storage or private payroll. Local natural resources retain their existing rules.

## How to read the evidence

[Download accounts](../results/m63/boundary.csv). Each row follows one commodity through day 1, 7, 30, 60 or 90. Opening plus production and imports less use and exports gives closing holdings. Rejected offers stay in local holdings. Market stock excludes private goods, kits, bread in transit, pantries, relief and bakery supplies. Use covers food eaten, tool wear and recipe ingredients. Receipts and spending are external flows per good. Treasury, total cash, gaps, deaths and Matilda’s coins repeat across goods at each checkpoint. Never sum those repeated columns. Matilda is resident 8 of village 53.

Every simulated hour the example reconciles all twelve goods and combined coins including personal wallets, treasury and dues fund. All three observed controls must end byte-identical to ordinary serialized worlds after removing observation counters. These checks cover play from staging onward. See [M62](earnings.md) for opening accounts. The [finite model](../spec/Boundary.tla) checks a small settlement example only.

## Reproduce

```sh
cargo run --release --locked --example boundary > /tmp/trade.csv
cmp /tmp/trade.csv results/m63/boundary.csv
cargo run --release --locked --example postings -- 53 1 no_boards > /tmp/john.jsonl
grep '"turn":109378,' /tmp/john.jsonl
```

The stream accepts seed, days and either control or no_boards. The first record lists initial balances, plane, places and people. Later lines give the scheduled actor, site, activity, new events, event truncation count, output and changed balances as account, before and after. Numeric prefixes are person IDs except for pantry locations and packed provisions. Export income and imported loaf counters are cumulative statistics. Keep them separate from cash and inventories.

These are net changes within a turn. They can hide offsetting transfers. The engine does not yet assign a legal owner, authorizer or agreement to every movement. The journal covers scheduled play in two cases. It does not model every private obligation or unify the warmup and playable rules. Those remain open under the [single-village plan](../ECONOMY.md).
