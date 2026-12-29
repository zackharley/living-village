# M70.1–M70.8 · When the last forester leaves

In village 4, Rose had saved 615 coins. Peter, a smith, described what he earned. Rose expected 11 coins from two days learning smithing and ten from staying in forestry. Rose switched. Six other foresters left within another 250 minutes. There were still 491 loaves at the market when John, the last forester, accepted a carpentry apprenticeship. The stalls looked healthy even as the village lost its source of fuel.

This happened in an early version of the new rules. In the revised version workers discount a mentor’s earnings according to trust and budget four coins if they expect to need a woodworking plane. Only Rose left forestry. Rose trained as a miller with Agnes instead. By day 30 the village had nine foresters and all 49 residents were alive. Both assumptions changed together. We have no evidence that the chosen discount is historically accurate.

[Read the decisions](../results/m70.8/decisions.csv) · [Compare villages](https://zackharley.github.io/living-village/#bread) · [Design questions](../EMPLOYMENT.md)

## M70.1 · Did switching pay?

We revisited each of the [116 starts by 114 people](../research/employment/changes.csv) in the ten ordinary M70 runs. Just before each decision we copied the world and prevented that worker from accepting a new local apprenticeship for the rest of the month. The original path left the worker with more cash in 58 comparisons, less in 55 and exactly the same in three. The remaining time varies. We measure ending balances, including expenses and subsequent opportunities. The same person can appear twice. These comparisons exclude the separate old assignment rule.

In the original village 53, keeping Matilda in carpentry left her with 333 coins. Allowing the move into forestry and stopping the second switch left her with 360. Her actual two switches left her with 355. No villager saw those [alternate endings](../results/m70.8/held.csv).

In the revised run Matilda went directly from carpentry to milling after 3,374 minutes. With no coins left, Matilda expected zero coins from carpentry over two days and seven from learning with Peter. She finished with 363. Moving five coins from the player to Matilda at the start let her commission a plane after 41 minutes. She finished as a carpenter with 418 coins. The gift changes the whole village’s subsequent history.

## M70.2 · Why village 2 recovered briefly

Under M70 with slow regrowth, the bakery had consumed 314 units of fuel by day 20. Deliveries stayed flat through day 25. At elapsed minute 36,148 the cart delivered four units. Bakers John and Edith immediately made 27 loaves together. Five minutes later Agnes and Alan made 28 more. Rose, the first carpenter to change trades that morning, left for forestry at minute 36,174.

We restarted from day 25 and blocked new local apprenticeships for existing carpenters. The first 55 loaves still appeared. In a separate replay we stopped cart service for the remainder of the run. Baking did not resume on day 26. The cart carries both flour and wood. The timing rules out the switches as the trigger for those first loaves. Later deliveries and staffing can still affect survival. The original run had one death at day 30 and all 49 by day 60.

## M70.3 · What a worker remembers

The new mode uses eight private daily work records per person, grouped by trade and site. Six retries on one day can prompt a visit to market. They count as a single day of evidence. An interruption remains open until successful work or a trade change. Recovery time measures first observed failure to paid return. A worker has no access to tomorrow’s resource renewal. Existing testimony, place memories, food leads, tool leads and legal duties keep their original storage and rules.

Age is measured from the latest observation in each daily record. Earnings get weight four for six hours and two through 24 hours. Older days contribute weight one and only whether work occurred. For forecasting we assign a productive day a rough four coins and an idle day zero. After four days a record is inaccessible, extended to six when asked about a trade as a mentor. Retrieval never updates the timestamp. Evictions are counted. The last comparison retains its source, evidence time and estimates. This models lost detail and uncertain inference. There is no random fabrication, rumour network for wages or general rewrite of crime memory. The six-hour and multi-day thresholds are hypotheses.

Daily samples across 490 ordinary residents yielded 29,399 clear records, 41,160 partial ones and 36,750 inaccessible ones. A matching cue would have brought 24,990 of the inaccessible records back as partial recollections. These are repeated probes of retained records. At day 30 the serialized diary averaged 1,012 bytes per resident. The 252 household groups held 415,742 coins in total, down from 426,152 under M70. These large starting and ending purses are a limitation when testing poverty.

## M70.4–M70.6 · How a shift gets funded

The treasury remains the employer. It aims to cover one loaf per person plus the larger of today’s and yesterday’s observed local purchases. Each paid local sale also authorizes a replacement until midnight. Use the larger of the remaining target and unfilled replacements. Without replacements the initial 500 loaves kept the bakery idle long enough for all ten villages to lose their bakers. None produced a loaf that month. We retain that failed experiment as pilot.

For each bid, value expected local units at one coin, include a payable explicit export quote for one loaf if available and allow two coins for flour and fuel combined. Bake when the margin covers the wage or stock is below one loaf per person. The latter is public relief. Actual costs and wages across the supply chain still draw on the common treasury. Export settlement uses M63. The default buyer purchases one loaf per shift plus overflow under the existing capacity rule. Closed and finite buyers test zero exports and up to eight loaves daily at four coins each. Rejected goods stay in stock.

A baker starts at one coin, earns two from 12 practice shifts and three from 100. Low stock with recent purchases adds one, and fewer than two distinct bakers paid that day adds another under the same conditions. This is a proxy for labour availability. Bids settle immediately after checked inputs and funding. The payday experiment sets aside net primary earnings until the worker’s first turn next day. Uncollected amounts stay in the accounts. Debt and commission deductions still occur at work. Other trades keep their M70 wage.

Workers compare two days of personal take-home earnings with a local mentor’s report. Prior recoveries can support waiting. An open casual job is worth one possible coin. Six hours of training cost half a working day. Beginners discount the mentor’s earnings by a quarter. Old reports lose half their value. Trust scales the remainder between half and full credit. A household head with dependents budgets an extra loaf if none is packed. Urgent need can block training. The older automatic shortage assignment is disabled in this mode. Tool purchases still use existing affordability and access checks. The model lacks firm-specific offers, guaranteed hours, household-wide optimization, separate business accounts and explicit prepaid contracts.

## M70.7–M70.8 · What changed in a month?

Ten matched villages each started with 49 residents plus the player. Each row covers 490 people across ten separate worlds. Deaths include all causes. Empty hours count village checks. Priced out counts resident-hours with hunger at least 110, no carried loaf, available market bread and too little money. Deaths and empty stalls both remove people from that count.

| Rules | Baked | Local purchases | Changes | Empty hours | Priced out | Deaths |
|---|---:|---:|---:|---:|---:|---:|
| M70 | 135,969 | 29,391 | 116 | 15 | 8 | 0 |
| Career rules alone | 161,367 | 29,428 | 21 | 0 | 2 | 0 |
| Bakery rules alone | 28,762 | 27,073 | 175 | 715 | 1 | 98 |
| Both, flat wage | 45,860 | 29,426 | 35 | 0 | 1 | 0 |
| Both, skill wages | 45,532 | 29,426 | 36 | 0 | 1 | 0 |
| Bread costs one more | 45,022 | 29,419 | 39 | 0 | 80 | 0 |
| Next-day wages | 44,376 | 29,418 | 36 | 0 | 31 | 0 |
| No shared pantry | 48,252 | 29,395 | 26 | 0 | 2 | 0 |
| Slow woodland, M70 | 51,345 | 18,244 | 155 | 2,903 | 8 | 436 |
| Slow woodland, revised | 23,548 | 20,301 | 111 | 2,243 | 1 | 390 |

The largest change was in sales to outsiders. Exports fell from 107,135 to 16,120 while meals rose from 29,378 to 29,397. In ordinary revised villages regular bakers worked 2,940 shifts for two coins each and veterans worked 306 for three each. No novice baked there. The emergency premium and novice rates need controlled tests. The average absolute error was 4.17 coins across 1,309 completed forecasts. We score the selected path’s primary net earnings for two days, excluding the possible casual coin. Overlapping forecasts are skipped and workers who die before review can be missing.

**Keep the experiment optional.** At slow renewal, all 490 residents died by day 60 in both versions. Three additional seeds, 101–103, had no ordinary deaths in either version. Under slow renewal all 147 died by day 90 in the revised runs. Daily harvesting opportunities fall from 20 to five. The cart and foresters can fail separately. Test why nobody returns to an abandoned trade when every local mentor has left before expanding beyond bread.

## Audit and reproduction

Run each example with `cargo run --release --locked --example NAME` from the root. Output is CSV. All scenarios use the same M70 starting procedure. The 82 M70 trials remain historical controls. New trials leave out pottery, the smith death and unrelated workshop variants.

- [bread](../results/m70.8/bread.csv) checks all twelve goods and cash hourly. Opening loaves plus baking and relief imports equal closing holdings plus meals and exports. Holdings include the stall, inventories, packed provisions, pantries and reserve. Sales move loaves between holders. Receipts are separate from wages. The declined and missing columns count attempts. Missing input retries are recorded with the career rules active. The forgotten column counts evicted daily records.
- [continuations](../results/m70.8/held.csv) branches from the original 116 decisions. [working_days](../results/m70.8/decisions.csv) follows selected actors and the day 26 delivery. A delivery row identifies whose scheduled turn triggered the cart check. That person need not be the driver.
- [household_pay](../results/m70.8/households-pay.csv) groups starting kin and dependents with their head and reports lodgers separately. Net primary pay excludes market labour and tools. Closing purchasing power sums individually affordable loaves. Daily memory samples classify retained records by age and count possible cue recoveries. Diary bytes measure serialized JSON at day 30.
- The finite Bakery model checks simplified conservation and recall guards. Rust tests cover actual bids, uncertain reports, reload, delayed pay and aging. Neither establishes that the economic assumptions are correct.
