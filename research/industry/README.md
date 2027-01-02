# Why the industry change is held for review
[Who receives the profits and who restarts production? 275 trials](OWNERSHIP.md)

[Who earns money from local services? 110 trials](SERVICES.md)

[Household budgets and the 88 new replays](HOUSEHOLDS.md)

[Follow Edith and William through the income experiments](CIRCULATION.md) · [Review 341 replays](check.py)
[Economic ledger and implementation plan for B and C](ECONOMY_BATCHES.md)

The proposed economy has a bakery and joinery. It imports flour and wood at one coin per unit. Each daily review orders up to a target of 150 units per good subject to treasury funds. These are trial settings. People retain their original skills but a job title no longer produces wages or goods. Market day labour, relief and household transfers remain available. M112 saves remain separate.

## What happened to Edith

On the thirteenth day in Village 53, Edith 32 died of starvation. The market held 201 loaves and Edith had no coins. A village can have plenty of bread while most households have lost access to income. There are initially only eight potential business positions across the two medium buildings, before profitability reduces hiring. Casual market labour pays one coin and is available at most once per three hours across the village.

## What the replay establishes

We ran eleven seeds at both one and six coins per board. Each run begins with 49 residents and an idle player. At 10 am after 180 days, only 139 of 1,078 resident appearances survived. The same residents appear under both prices. All 939 deaths recorded starvation damage. Immediately before the fatal turn, 937 people carried no bread, had less than the price of a loaf and faced a stocked market. One faced an empty market. One fell outside those categories. This is a snapshot of affordability at death. It cannot establish that a specific lost job caused a particular death.

Village 48 at one coin imported 99 flour and made 1,331 loaves. All 49 residents died. Removing the missing miller as a production bottleneck did not repair access to food.

## How to check it

Run `cargo test --release --locked --lib town::tests` and `cargo run --release --locked --example industries > /tmp/industry.csv`, then `diff -u research/industry/replay.csv /tmp/industry.csv`. Daily checks compare actual staff contracts with business opening hours and capacity. The CSV contains cumulative counts at 10 am on three dates. Fatal-turn categories are mutually exclusive. The small Industry model checks roster capacity independently of attendance and day changes. Rust tests exercise sourcing, including a circular recipe and the paid import path.

Do not use the observed death count as an acceptance target. Before merging, trace household income and bread purchases and compare plausible sources of paid work for the population. Keep the staffing limit intact. Any new local industry needs a complete definition.
