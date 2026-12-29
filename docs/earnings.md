# M62 · Where did Matilda’s savings go?

In village 53, thirteen carpenters share one plane. At 09:41 on the first morning Matilda (8) tried to work while Agnes (30) was using it. Matilda earned nothing for that attempt. By day 30 she had missed 62 attempts and her 30 coins were gone. Over the entire opening history she completed 49 shifts and missed 391 attempts. She earned 90 coins after debt deductions and spent 118 on bread. She had two coins when the player arrived.

Thomas owned the plane. During the opening months the society rules are off, so anyone at the bench can use an idle plane. Thomas also missed work that morning, one minute before Matilda. The tool remains occupied until its user finishes, typically on their next scheduled turn. The next question is how much time the carpenter actually needs the plane.

## When did the trades diverge?

| Median across 100 villages | Initial coins | Day 1 | Day 30 | Player arrives | Completed shifts |
|---|---:|---:|---:|---:|---:|
|582 carpenters|19|20|1|2|92|
|4,318 other residents|19|22|105|575|450|

Village 53 had the largest crew in this sample. In the 18 villages with four carpenters the median carpenter finished 137.5 shifts. In the seven villages with eight, that fell to 73. In village 53 the median was 45. Doubling the crew nearly halved paid work per person. These villages also differed in other ways.

Every carpenter’s first recorded plane failure involved another user. Immediately after each failure, two disposable copies retried the checked work transition. The unchanged copy still failed. With the plane placed back on the bench, all 582 succeeded. This isolates the immediate obstacle. A missed attempt need not cost a full shift over a day. Giving everyone tools could change schedules, stock, prices and later decisions.

## What happens over a year?

The M61 audit found ten villages with at least one affordability gap in the first 90 days. We deliberately reused these ten, so these totals describe a group selected for hardship. The player remained idle. Each hour we counted living NPCs with stored hunger at least 110, no personal loaf, bread in stock and insufficient coins at the current price. Repeated observations may cover one episode. Access to household food and help remains possible.

| Opening wallets | Gaps through day 90 | Through day 365 | Hunger damage events through day 365 |
|---|---:|---:|---:|
|As earned|1,070|4,805|23|
|Equal within each trade|1,014|4,213|16|
|Equal across all NPCs|0|14|0|

All arms preserved total NPC coins. Remainders rotate by seed within each group. Only opening wallets changed. No one died. Village 53 contributed 4,341 ordinary gaps. All 14 late gaps after village-wide redistribution arose in village 69. Starting wealth across trades matters even when the amount of money stays fixed. This test cannot establish the best remedy.

Sen’s work on entitlements motivates measuring what a resident can obtain. One follow-up would let a carpenter take other paid work during a wait and check who loses access to those jobs. Compare against a shorter plane reservation with the same worker schedule before changing gameplay.

## Reproduction

Run from the repository root with Rust 1.85.1.

```sh
cargo run --locked --release --example earnings > /tmp/earnings.csv
cargo run --locked --release --example wallets > /tmp/wallets.csv
cmp /tmp/earnings.csv results/m62/earnings.csv
cmp /tmp/wallets.csv results/m62/wallets.csv
```

[Earnings](../results/m62/earnings.csv) covers seeds 0–99. The observer follows World::playable through 179 days plus 600 minutes, then one day of field movement. Each checkpoint checks wallets, treasury and combined market and personal quantities including kits for all twelve goods. Exports, production, purchases, meals, tool use, credit, casual pay and commissions enter the reconciliation. The player is included in checks and omitted from the CSV. The final staged world must serialize identically to the ordinary opening. This checks end state and accounts at checkpoints, not every intermediate state. Time of first miss is in simulation minutes from creation. Holder is a resident ID in the same village. Blank means no miss.

[Wallets](../results/m62/wallets.csv) begins after staging, enabling survival, justice and village life. Counts are cumulative. Carpenter coins are a point-in-time total by current occupation. The full goods ledger only covers the opening. The later experiment checks wallet conservation at redistribution and engine invariants at both horizons. No new formal model or gameplay contract was introduced.
