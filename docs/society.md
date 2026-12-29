# Can the village carry on without Thomas?

In village 44 the player killed Thomas at 10 am. Peter (16) inherited the plane. William joined Peter at 17:38 that day. Edith (25) buried Thomas 3,998 minutes after the death. Hugh (31) produced the next boards 311 minutes later. Numbers in parentheses distinguish namesakes.

[Explore the village](https://zackharley.github.io/living-village/#society) · [Workshop events](../results/m50/workshop.csv) · [212 runs](../results/m50/society.csv) · [1,500 households](../results/m50/households.csv) · [The hard year](../results/m50/lean-year.csv)

## What worked, and where it failed

All eleven workshops produced boards again after the murder. The first new boards arrived between 2,625 and 4,309 minutes after the killing. In village 4 three more people died. All eleven vacant offices acquired successors. A seven-day mill stoppage left enough flour in reserve for everyone to survive the two-week study.

Over 90 ordinary days in seeds 0–99, 4,900 villagers took 119,463 loaves from household stores. Of 531 loans, 525 were returned. The 185 late notices include loans subsequently repaid. Eight cases were heard and two restitution payments made. Only one person died, but that death exposed a serious gap.

In village 53 Matilda (8) was waiting for the bench when hunger first damaged her health on day 9. She had no money. The stall had 499 loaves. On day 46 the stall still had 456 loaves and Matilda died penniless. Agnes (5), another carpenter, died of hunger on day 113. Four people were killed later. The year-long control runs in villages 7 and 44 had no deaths. The extra year in village 53 was chosen after seeing the failure. These three years cannot estimate a population rate. Investigate access to the bench, employment income, persistent injuries and missed relief before declaring the village sustainable.

## What changed in the crises?

Seeds 0–9 and 44 each ran the same shocks. In the public handout, ten people received six loaves each. With anticipated social costs enabled, people backed down 190 times and there were 32 nonfatal attacks over 72 hours. Without the additional cost, 39 nonfatal attacks occurred. This comparison includes downstream changes. We cannot claim that every reconsideration prevented a crime.

| Two weeks after farming stopped for seven days | Aid handed out | Deaths | Longest observed meal gap |
|---|---:|---:|---:|
| Ordinary reserves | 0 | 0 | 957 min |
| Low reserves and no public aid | 0 | 1 | 9,085 min |
| Low reserves and local relief | 44 | 1 | 8,550 min |
| Low reserves and imports permitted | 51 | 1 | 8,550 min |

Low reserves cap market bread at 40 and flour at 10 and remove stored grain. Personal stores remain. The reeves imported ten loaves in total. This aid was too limited to establish whether a larger program would save lives. Under complete food removal all 539 NPCs died within seven days. That branch deliberately removes new output and blocks imports. Hunger damage is accelerated and interrupted fasts leave cumulative injuries.

## What the rules cover

- M41 uses a visible audience, employment, friendship and memories of Hall visits to estimate risk. An abandoned lead is discarded. A report is evidence of an observed action, not access to private motives.
- M42 assigns a head, kin, dependants and lodgers at initialization. A head can pay for bread in the market, carry it separately and deposit it at home. Household members except lodgers can draw from the pantry. These are generated relationships, without a detailed genealogy.
- M43–44 support coin credit, temporary tool loans and six-hour plane permission. A borrowed tool improves output on eligible shifts until overdue. Coin borrowers can approach trusted neighbours. Player loans use the same settlement rules. Jobs and offers remain simple. There is no general bargaining or property law.
- M45 reserves a unit of flour and wood for each batch of 14 loaves. Millers need grain. Market visits trigger batched cart transfers at most once per three hours. The player can deliver one unit for a wage once an hour. Carts are abstract. The bakery sells one loaf or overflow to outside merchants. The output column measures gross production before sales and scenario losses.
- M46 uses the existing estate and extends it to personal inventories. An eligible local visitor can bury a reported victim after a day. Some villagers retrain when public stocks run low. Training is a timed delay. Debt succession and inheritance disputes are simplified.
- M47–48 use a village office with limited service times and weekly dues from solvent visitors. At the Hall two distinct witnesses can support a one-coin order. Cases with insufficient evidence can close after a day. Collection requires another encounter and money to spare. The system lacks cross-examination, appeals and competing legal jurisdictions.
- M49 allows donations and local purchases under policy 1. Policy 2 adds two imported loaves for three coins. Policy 0 disables public relief. Policy 3 in the public comparison uses policy 2 with M41 risk disabled. The store distributes at most one loaf every ten minutes to an eligible visitor. There is no migration model or organized revolt.

## Verification and open questions

Run `cargo run --release --locked --example society` and `cargo run --release --locked --example lean_year`. The first emits summary rows, HOME rows for each ordinary cottage and TRACE events for village 44. The second records damage and deaths in village 53. A fatal starvation tick produces both a damage record and a death record. Count deaths only once. Calendar days in that trace are elapsed 24-hour intervals since the 10 am opening.

Household health is the minimum at the end. Gaps count time from the opening or last meal to an observed turn. Sleep, work and visits count activity labels. Net positive coin changes on work turns approximate earnings. Open loans count borrowers still owing an item or coin. These summaries cannot establish hours worked or who actually spoke. The audit checks world invariants, public funds and relief stock. It does not prove conservation of every commodity.

Steward.tla checks a bounded loan, purse, transfer and food model. Rust checks exercise actual household claims, witness risk, inputs, permission, court orders and replay. Use E, J and F3 in Godot as described in [the controls](observer.md). A human playtest is still needed to see whether someone can discover the workshop history without F3. The original [roadmap](../ROADMAP.md) remains the reference for outstanding scope.
