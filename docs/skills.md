# M72–M79 · Who bakes when the bakers leave?

[Try the comparisons](https://zackharley.github.io/living-village/#skills) · [320 replays](../results/m79/recovery.csv) · [Village 7 work records](../results/m79/learn.csv) · [M71 control](collapse.md)

## Rose kept her job

We reassigned the professional bakers to brewing at the start of village 7. They kept their baking experience. We left the ovens, ingredients and outside buyers alone. Under M71 the village baked nothing. In the combined replay John (30), one of the former bakers, made seven loaves. Rose (7), a smith with no baking experience, tried too. Her first batch used flour and fuel but yielded nothing. She made seven loaves on each of her next two attempts, fourteen on the fourth and none on the fifth. All five times she was still a smith. Skill changes the odds. It cannot guarantee the next result.

## Hugh used two trades

In a separate replay, woodland renewal fell from twenty opportunities a day to five. Hugh (41) left forestry to learn milling. His first supervised attempt with Agnes (37) produced no flour. He learned from it, milled five units alone and completed three more guided batches with other millers. Later, while still a miller, he earned two coins cutting five units of wood. A village can now have zero professional foresters and still produce timber.

## How many people died in 60 days?

Each cell counts all deaths among 490 residents in ten separate villages. The player stayed idle. Each row uses the same ten openings. The daily limits refer to new opportunities to cut wood. The no-bakers experiment starts with ordinary regrowth. The final column removes grain, flour and wood stocks, bakery inputs and field and woodland regeneration, including opening harvest opportunities. Existing bread can be eaten. No new bread can be produced.

| Work rules | 20 | 10 | 5 | No professional bakers | No new food |
|---|---:|---:|---:|---:|---:|
| M71 | 0 | 98 | 490 | 490 | 490 |
| Experienced workers only | 0 | 0 | 0 | 0 | 490 |
| Open work, fixed side skills | 0 | 17 | 316 | 0 | 490 |
| Learn alone | 0 | 0 | 49 | 0 | 490 |
| Learn only with guidance | 0 | 8 | 255 | 0 | 490 |
| Learn both ways | 0 | 0 | 37 | 0 | 490 |

The experienced-only rule did best in severe scarcity. Across ten villages those workers ruined 96 baking batches. With both kinds of learning, failed attempts used 1,201 units of fuel. That is one plausible cost of opening the ovens. Every change alters subsequent decisions, so we cannot attribute individual deaths to specific batches. The 12-death difference between independent and combined learning is a small sample, with no evidence yet that supervision helps in every village.

## Two ways to get misleading results

Under severe scarcity we also changed how often workers tried again. Without remembering missing inputs or funding beyond the common two-hour cooldown, all 490 survived. But people spent time on 79,836 blocked shifts. With longer personal retry delays that fell to 28,262, with 453 survivors. Adding one market claim per trade per 90 minutes reduced blocked shifts to 3,098, with only 310 survivors. Both extra variants are research controls. Failed attempts, blocked shifts and interrupted lessons are different events.

In the no-bakers experiment, opening work without learning saved everyone but wasted 11,797 units of fuel on failed batches. Combining both forms of learning saved everyone while wasting 1,796. Survival alone would miss that difference.

## What the rules actually do

- **M72** separates a temporary shift from a paid occupation. Four bread-chain activities share the rules in src/skills.rs. Gathering wood and grain, milling and baking still require the correct workplace. The ordinary player starts the experiment with no practice. Other goods use existing rules.
- **M73** schedules travel and work. Untrained solo attempts take 75 village minutes, experienced ones 45 and guided attempts 25. Safety, position, resources and funding matter. Settlement checks again at completion. Inputs are competitive and are never reserved. A failed funded attempt consumes inputs and pays nothing. Partial batches yield half rounded down. Ordinary yields are 14 loaves or five other units. Missing inputs confer no skill.
- **M74** starts solo full success at 10% for bread, 20% for flour, 35% for wood and 30% for grain. Each effective practice point up to 16 adds five percentage points. Knowledge adds up to 20 points. Full success caps at 98%. A further interval of up to 20 points allows partial success with at least one point left for failure. The draw is keyed by village, minute, worker and task. Independent learning awards one practice and one knowledge point on any settled attempt, including failure.
- **M75** checks for a local expert with 30 effective practice points already working in the trade and enough time remaining. One learner at a time can use that work interval. A changed calendar ticket invalidates supervision. The demonstration adds 35 points to the chance of a full batch and awards three practice and four knowledge points instead of the solo gains. A bread-chain trainee needs a full batch and at least 12 practice points to graduate in the learning variants. The original recruiter need not supervise. Teaching costs attention through a single available slot. No teacher fee or lost output is modelled. In the guidance-only control a trainee can stall without a teacher.
- **M76** retains accumulated practice and separately discounts readiness after seven idle days. After another 30 days up to 30 practice points are unavailable. Renewed practice accelerates recovery. This is a simple model of procedural rust. Personal memories of blocked opportunities delay retries by six hours per consecutive block up to two days. An actual attempt resets the streak.
- **M77** pays one coin for partial output. Full bread batches use the bakery bid. Other experimental shifts pay one, two or three coins at practice thresholds of 0, 12 and 100. Pay comes from the treasury. Temporary earnings are tracked separately from primary forecasts, debt deductions and deferred wages. Primary shifts retain their existing production rules.
- **M78** uses market observations during daylight. Low supplies below 100 bread or 50 units of a relevant input prompt interest. Workers rank the relative gap, personal skill and hunger for bread. These thresholds are heuristics. Workers cannot see the future. They can arrive to find rivals already used the supplies. This still needs better capacity and earnings signals. Existing apprentices in other industries retain the old timer.
- **M79** checks money and all twelve goods daily. The first six policies cross five conditions and ten seeds. Two additional policies cover only severe scarcity. M71, return and open retain the old formal training timer. The learning variants also change graduation, so comparisons with open include that change. Return requires at least 12 recorded points. Open freezes learning on temporary attempts. Ordinary paid work can still teach. All policies retain the old external buyers.

## Reproduction

Run `cargo run --release --locked --example recovery` and `cargo run --release --locked --example learn`. The Observatory compares both CSVs byte for byte and checks shared M71 controls. Rows cover days 30 and 60. Counts are cumulative except alive, occupations, household cash and current jobs. Household cash is the upper median across family groups including deceased members, with lodgers separate. First refill measures hours between the first observed empty stall and first positive hourly sample. A blank means no observed cycle. Experienced side shifts include newly qualified volunteers. Blocked counts unsuccessful funding or input checks. Waste counts zero-output batches, excluding the shortfall on partial batches. Work records list settled attempts, including failures, with post-attempt skill. Worker numbers distinguish namesakes.

The controls test the 60-day horizon only. This remains optional in the app. Next investigate why experienced workers cannot signal availability locally before novices commit scarce inputs.
