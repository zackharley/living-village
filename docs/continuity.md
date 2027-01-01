# Why Peter kept waiting for a woodworking plane

## What happened in the M109 replay

Village 53 had 49 residents. Thirteen had been assigned carpentry. During the old opening simulation they shared one plane. The numbers after names are identifiers because names repeat.

At 9:49 on the first morning, Peter 23 reached the workshop while Agnes 30 was using the plane. At 12:30 Peter was already inside. Agnes 30 still had the plane. When Peter tried again at 15:21, Agnes 33 had it. Peter's first ten attempts failed. His first turn came at 10:44 on the fifth morning.

The simulation checked the plane whenever a carpenter tried to begin work. Another worker held it until the end of their task. A failed check usually cost the carpenter another wait. The opening gave nobody a reservation or a place in line. The carpenter's assigned occupation remained attractive to the routine after repeated failures.

- 5,219 failed checks and 616 successful starts. Another person held the plane at every failure. Of the failures, 2,608 happened on arrival and 2,611 happened inside. The replay recorded 5,106 immediate waits for the bench.
- Peter had 414 misses and 44 starts. Agnes 5 went 90 attempts without a turn. Other activities could occur between attempts.
- The first 90 days produced 2,464 misses. The next 89 days and ten hours produced 2,390. The final 24 hours alone produced 365 when the shorter field tasks began. Comparing counts without time and opportunities exaggerates the change.

The original study switched to funded jobs after those months. Its plane count cannot tell us whether positions in a live business were oversubscribed. We keep that study for reproduction.

## One clock from the first morning

The game now creates the town, its institutions and the current economic policy at minute zero. Choosing a later arrival runs the same events with an idle player already present. There is no staged reset of residents, money, skills or memories. Earlier releases can open their own saves. The archive commands and examples reproduce historical research only.

The small Continuity model checks that joining preserves simulated history in an abstract clock. The Rust test compares serialized worlds after a save and 30 days of unattended time against a direct later opening. It covers one seed. Neither check establishes that the economy is healthy.

## What the new game exposed

We ran eleven villages at two prices per board for 180 days plus ten hours. Each starts with 49 residents and an idle player. No live run touched the old plane counter. That tells us which path ran. People can still waste time.

Village 53 lost 16 residents at one coin and 12 at six. The first run recorded 183,675 routine choices. In 61,780, another option besides going home also qualified. Those include mundane choices such as working versus reading notices. A separate 4,156 attempts at ordinary public work ended in a 90-minute wait. In 4,075 cases the worker had already failed since the last observed successful public work choice. We still need a rejection reason for each one.

Village 48 had no miller. Nobody produced flour at either price. At one coin, the 10 am sample after 21 days showed zero flour and 181 loaves. After 24 days the village had 499 grain and no bread on sale. All 49 residents had died by the 32-day sample, each with starvation damage on the fatal turn. A change in board price could affect earnings but could never teach a villager to mill grain under these rules. Bakery and joinery training leave this trade uncovered. Calling this a normal famine would conceal a missing capability.

## Why Hugh ate

At 10:07 on the first morning in Village 53 at one coin, Hugh 4 had 24 coins, two loaves and a two-hour bakery shift paying two coins that could start before closing. His hunger was 70. The meal took 15 minutes. Eating was reasonable. The interesting question is whether the same choice would make sense with 125 minutes left before closing.

World events and some emergency and social responses can take a turn before routine selection. The town handles business decisions separately. For routine choices, src/town/mind.rs takes the first eligible action. Hunger of 69 with food qualifies for eating. Without food, money and a retry timer can qualify someone for shopping. Exhaustion, night, remembered work, casual work, public work, notices and home follow in order. Memory can exclude an expired offer. The routine does not estimate hunger after a shift or compare how long each alternative takes. F3 reports the last routine evaluation, which can predate the current action.

## What to test next

The Sims offers a useful precedent for scoring actions by the needs they satisfy. Jeff Orkin's work on goal-oriented action planning in F.E.A.R. shows how to choose steps towards a goal when conditions change. We can use a small part of each approach.

1. Keep physical and legal checks in the world. Separate what a villager believes possible from what succeeds. A stale memory of a job can justify the walk.
2. Let places and people offer actions with prerequisites, duration, costs and expected effects. Evaluate a few short sequences such as eat then work, work then eat, or earn a coin then buy bread. Estimate household reserves, hunger by completion and missed earnings using personal evidence. Preserve emergency interruptions.
3. Keep a chosen plan until a meaningful change. A busy bench with a known finish time can justify waiting. A closed workshop should change the plan until a reopening notice or a later check. Record the reason and source in decaying memory.
4. Compare the proposed choices offline with the current ones before changing play. Hold Hugh's memory constant and vary closing time, hunger and food. Hidden stock changes must leave his choice unchanged until someone observes them. Count repeated failures per opportunity, lost hours, abandoned plans, household meals and deaths with individual traces. Separately test whether someone can discover milling work and learn it without a teacher.

The new inspector exposes the current ranking. These planning changes remain proposals.

## Reproduce

Run `cargo run --release --locked --example continuity`. The [raw JSON](../results/m112/continuity.json) includes historical workers (misses, arrival misses, immediate waits, longest miss streak, starts), Peter's first twelve checks (minute, arrival, holder or null on success) and phases (start, end, misses, starts). Each live run includes the first meal versus shift decision, up to four competing choices, deaths (minute, name, assigned trade, starvation damage, market bread) and daily samples (elapsed days, alive, bread, cumulative bread output, grain, flour, wood, closures, staff by property). Snapshots are taken at 10 am. Zero stock at a snapshot says nothing about private pantries.
