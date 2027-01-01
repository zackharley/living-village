# M80–M86 · Who gets the last load of firewood?

[Explore village by village](https://zackharley.github.io/living-village/#orders) · [All runs](../results/m86/orders.csv) · [First week at work](../results/m86/agreements.csv)

In Village 7, carpenters and bakers depend on the same woodpile. The forest replaces five units a day. Under M82, all 49 residents survived two months, but shoppers would have found no bread at 445 of our 1,440 hourly checks. The bakery closed with 7,033 coins. Money alone couldn't get dry wood to the oven.

We replayed the same opening with M83. When fewer than ten units of wood remain, the price rises to three coins. Carpenters can match two. If fuel or bread is running low and the bakery can pay three, carpenters have to wait. We counted 466 such delays, including repeat attempts. Wood output barely changed (1,282 to 1,285). The village made 36 fewer boards, baked 2,411 more loaves and served 958 more meals. Bread was available at every hourly check. Brief shortages between checks are possible.

## Who got paid?

Hugh 41 was already listed as a miller when Agnes 37 taught him. Nearly 54 hours into Village 7 with all the new rules, Hugh's first lesson produced no flour. Hugh earned nothing. Agnes earned one coin for teaching. Hugh gained three skill points and, about fifteen hours later, made five units of flour alone for one coin. Three further lessons brought him to skill 13. A job title tells you where someone works. Skill tells you what they can do.

The mill pays from public funds. The bakery has its own till. In this run the bakery started with 600 coins, received 7,857 from bread sales including exports and relief purchases, spent 1,894 on supplies and 1,390 on pay, and finished with 5,173. The 32 teaching coins across all trades include work outside the bakery.

## What changed across ten villages?

Each row repeats the same ten openings with 49 residents apiece for 60 days at five wood per day. Each step keeps all earlier rules. Counts are totals across the ten runs. The same people reappear in each row.

| Step | Deaths out of 490 | Empty hourly checks | Loaves baked | Boards | Blocked or refused attempts | Failed bakes |
|---|---:|---:|---:|---:|---:|---:|
| M79 Practice |37|4428|54760|17614|28262|1201|
| M80 Bakery till and reservations |298|5913|41729|17824|41741|601|
| M81 Market notices |42|4450|55344|16155|4739|1406|
| M82 Wage offers |26|4478|56324|16211|4936|1394|
| M83 Input prices and priority |0|0|83277|16035|4345|4|
| M84 Teaching fees |0|0|83277|16035|4345|4|
| M85 Family budgets |0|0|84183|15957|4404|3|

M80 made it much easier to waste a trip. Workers could still leave for a job even when the bakery would turn them away on arrival. There were 33,059 refusals. M81 filtered trips using vacancies at the market. Refusals fell to 917. We haven't isolated how much of the mortality spike came from travel, reservations or pay. Blocked attempts and refusals count different points in the hiring process. Neither measures hours lost.

M83 produced the largest remaining survival gain. It changes both prices and who has first claim. The carpenter's two-coin limit is a rule we chose. The workshop has no competing till, and a delayed worker may try again before the cart arrives. This experiment cannot tell us whether independent buyers would settle on the same allocation.

## What the rules cover

- The village funds one communal bakery with a quarter of public cash up to 600 coins. Active temporary baking agreements reserve a batch and maximum pay. The cart or a carrier must still deliver supplies. Prices for flour and wood rise from one to two below 50 units and three below ten. The bakery bids high below ten stored fuel or 100 market loaves.
- Temporary workers ask one, two or three coins for full output as skill reaches 0, 12 or 100. Scarcity or a tight family food budget can raise the ask. The employer caps the offer using estimated output value, ingredients and teaching costs. In the severe runs 734 contracts raised potential pay. Actual earnings depend on output. This mechanism covers temporary work only.
- A completed supervised lesson pays the teacher one coin even if the pupil fails. Supervision occupies one teaching slot. The teacher can still produce normally. Adding fees alone moved 337 coins in the severe runs without changing the table's outcomes.
- Hungry relatives can receive the missing coins for a loaf from someone present in their household who retains two loaves’ worth of cash. Only eight coins changed hands this way in the severe runs. Giving household heads the family cash at the start produced 13 coins of help across ten ordinary villages and no deaths with or without household rules. No measured run recorded a cautious worker passing up every option. The risk rule needs a stronger test.

## M86 checks and limits

The 320 runs cover ten openings, seven versions and four conditions (20, 10 or 5 daily woodland replenishment, or reassigning the bakers). Two extra comparisons remove wood and grain inputs together or pool family cash. At zero inputs nobody baked and all 490 residents died under each version tested. When the original bakers changed jobs, everyone survived but failed bakes rose from 1,796 to 1,927. Training waste still matters. External buyers and the existing public economy remain in place.

Run `cargo run --release --locked --example orders` for day 30 and 60 snapshots and `cargo run --release --locked --example agreements` for finished practice shifts. Each day the replay checks money, all twelve goods and the bakery ledger. The Observatory rebuild compares the old controls against M79. Stage 85 is the complete ruleset. M86 adds the evaluation. Counts of signed terms include unfinished shifts. Zero contract counters in M79 mean the feature was absent.
