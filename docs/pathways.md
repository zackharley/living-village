# Can a carpenter learn to bake?

[Follow a worker in the Observatory](https://zackharley.github.io/living-village/#pathways) · [Study data](../results/m111/pathways.jsonl)

John 44 started as a carpenter in Village 3. Rose 22 started as a weaver. By the time John worked alongside Rose in the bakery, Rose had enough experience to teach him. They shared one lesson on day 59 and three on day 60.

In the matched run with teaching disabled, John still completed six paid bakery batches and earned 85 coins from casual work. Practising on his own left him with six points in baking. Four taught batches and two solo batches gave him fourteen points. At twelve points a worker can make a full batch. John finished the experiment qualified to do that. The run ends too soon to show whether the skill translates into a better livelihood.

In the Mac app, press Escape, choose **3 · Learn 60d**, then press F3 and inspect John 44. Both new villages offer six coins per board. The **Lessons** buttons open the starting day. The earlier Town buttons keep the M106 rules.

## What we tested

Each row uses the same ten villages, 49 residents per village and three merchant offers over 60 days. Merchants pay one coin per board, six throughout or six falling to one after ten days. The same populations recur across prices and treatments. An idle player takes no action.

|Rules|Bakeries closed|Joineries closed|Deaths|Market jobs|Completed lessons|
|---|---:|---:|---:|---:|---:|
|M106 control|43|20|14|6,599|0|
|Rotate sellers|0|20|14|6,608|0|
|Extra opening cash|1|20|13|6,662|0|
|Both business changes|0|20|13|6,646|0|
|Vary job search timing|37|20|14|6,565|0|
|Meal before work|46|20|16|6,595|0|
|Teaching only|47|20|14|6,591|340|
|Combined, teaching off|0|20|13|6,482|0|
|Combined, teaching on|0|20|10|6,467|293|

The combined trial rotates sellers, keeps ordinary startup funding, varies search times, allows emergency meals and enables teaching. Each isolated trial changes only its named rules. Once choices diverge, subsequent encounters, stock and timing can all change.

## M108 · Who receives a sale?

The original market credited the largest consignment first. The alternative gives the next sale to the next stocked seller in property order, with a separate cursor per product. Every sale consumes one unit and pays one seller. A sold-out seller is skipped. Rotation represents a shared stall where the sellers take turns. It makes no claim about which baker a customer likes.

We separately raised the cash a tenant must bring from one to three rounds of rent and overhead, plus the cost of two batches. At the original flour and fuel prices a new bakery needs 29 coins instead of 15, before any conversion. This comes from the tenant. No grant enters the village.

Rotation removed all 43 bakery closures in this sample. A larger cash requirement alone left one. Each treatment had 20 daily snapshots of the workshop property without a tenant across the 1,800 daily observations. Vacancy counts exclude conversions. The integrated run made 162,274 loaves compared with 162,621 in the control. No treatment had an empty bread market at a daily check. Shortages within a day remain possible.

**Decision.** Try rotation in the experimental scenes and keep the ordinary opening requirement. The older rule rewarded having the largest pile even when others had customers available. Rotation may protect weak firms too well. Stress it with declining demand before adopting it everywhere. Keep unprofitable joineries able to close. A lower closure count alone is insufficient evidence of healthy competition.

## M109 · What happens before player arrival?

We inspected seeds 0 through 99 at generation, after 90 days and at the playable opening on day 180 at 10 AM. Thomas and William start as carpenters. Most other occupations come from seeded draws over twelve trades. The generator never asks how many jobs a business can fund.

Carpenter counts were unchanged at all three snapshots in all 100 villages. Seventy-two villages began with more than four carpenters. Four is the later medium workshop limit. Only Village 53 had thirteen. In 72 villages the carpenters had less combined cash on arrival than at generation.

|Village 53|Carpenters|Their coins|Coins held by all 49 residents|Plane shifts|Missed plane attempts|
|---|---:|---:|---:|---:|---:|
|Generation|13|203|851|0|0|
|Day 90|13|8|10,254|305|2,464|
|Playable opening|13|18|20,489|616|5,219|

The older simulation runs most of this history with a single woodworking plane. A failed attempt can still lead to alternative work. The numbers establish when the cash gap appeared. They do not assign every lost coin to the plane. Switching to funded employers only at the opening means the player inherits a village shaped by different rules.

**Decision.** Preserve the outlier as a test. Compare a history with the same business rules from generation before putting a cap on starting occupations or changing initial savings.

## M110 · Can people get work or eat in time?

The market still offers one job per three-hour interval. Instead of always waiting 180 minutes between attempts, the timing trial uses a deterministic delay of 150–210 minutes. A refusal at a firm keeps its own cooldown. A worker still learns whether a casual job is available at the market. The timing change alone left total deaths at 14. In Village 53 at one coin, Peter 23 got two casual jobs instead of none and still died.

A worker at hunger 120 or above without food can use the wage to buy and eat a loaf before starting. The worker needs enough money and the stall needs stock. The worker spends 75 minutes on the meal and job together. This retains the existing upfront wage and one-hour commitment. Emergency interruption after payment is still possible under the existing scheduler.

In the control, two workers died of starvation at the first turn after paid market work with enough money and bread available. Neither exact sequence appeared in the meal-only trial, which recorded 410 meal breaks. Thomas in Village 5 survived. Hugh 38 in Village 53 still died after the price cut. Deaths overall rose to 16. Varying the search times alone also eliminated those two exact sequences. Changes to timing have wider effects than the immediate meal.

**Decision.** Keep the paid break in the experiment because it creates a plausible choice. Test queue fairness and the cost of interrupted work separately. The evidence does not establish a general survival benefit.

## M111 · Learning at work

A novice can take an ordinary vacancy in a new trade. Both teacher and learner count against staff capacity. Each needs a funded work order with wages and inputs reserved. A nearby coworker who has at least 30 practice points in the relevant trade and at least 25 minutes left on the current batch can teach one person during that batch. The learner must have fewer than twelve points. The teacher needs to complete the paid work before the learner settles. Cancellation of either ticket prevents the bonus.

The shared learning routine gives one point for practice or three with teaching. The previous skill level governs the current batch. A novice makes one fewer unit, with a floor of one. A worker can learn without a teacher. The employer pays normal wages. There is no extra teaching fee. Knowledge stays with the worker through a change of employer. The original occupation is retained as biography and still determines public fallback work.

In the combined runs, 111 resident histories recorded 293 lessons. Workers reached the full-batch threshold in a new trade 266 times, compared with 238 when teaching was disabled under otherwise identical rules. There were 363 hires outside the worker’s original occupation, counting repeat hires. Teaching is opportunistic on paid shifts. Long-term indentures, requests for a particular teacher, negotiated pay and skill-based recruitment remain open.

All ten deaths under the combined rules came from Village 53 across the three offers. Five occurred at one coin, three at six and two after the price cut. At six coins, Agnes 33 survived while Hugh 38 died, reversing their earlier outcomes. Peter 23 died under all three offers. Do not infer from the aggregate change that the same households always benefited.

## Reproduction and evidence

Run `cargo run --release --locked --example pathways > results/m111/pathways.jsonl`. The file has one line per seed. The ten replay villages are 0, 1, 2, 3, 4, 5, 7, 9, 44 and 53. Each has nine treatments at three prices. The other ninety contribute opening observations only.

- The birth, middle and start arrays contain carpenter count, carpenter coins, resident coins, cumulative plane shifts and cumulative misses.
- In trials, town, premium and shock identify the three price histories. Closures list bakeries followed by joineries. Vacant counts daily snapshots with no tenant at site 1. Empty counts daily snapshots with no market bread. Late counts the fatal post-work sequence. Cross counts hires outside the starting trade. Trained is instrumented only in teaching trials. Compare final skills for other trials.
- Each people row lists resident ID, health, market jobs earned within the trial, unsuccessful low-cash searches, completed business batches, lessons, last teacher, baking practice and carpentry practice. Each instruction row lists elapsed day, learner, teacher and site. Site 9 is the original bakery. Site 1 can change use.
- The example checks cash and twelve goods every day. The edition matches each control to the M107 archive by resident, death status, jobs, misses, shifts and total closures. Rust tests exercise the real transitions and save replay. The Apprentice model checks an abstract pair of paid shifts, cancellation and sales from two stalls. It cannot establish fair hiring or economic realism.
