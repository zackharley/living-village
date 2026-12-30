# M71 · Why did nobody bake?

[Compare the villages](https://zackharley.github.io/living-village/#collapse) · [Five-day accounts](../results/m71/collapse.csv) · [Apprentices](../results/m71/lessons.csv) · [John’s encounters](../results/m71/scene.csv)

## A sensible decision with a terrible outcome

In village 7, Agnes (22) heard what Rose (23) made as a smith. Agnes expected six coins over two days in forestry and nine if she retrained. In the next 159 minutes the other five foresters also changed jobs. John (20), the last, expected seven coins farming and four cutting wood. The market still held 428 wood and 497 loaves. Each worker had a reason to leave. Nobody had to foresee a famine.

The same Agnes later offered a way out to Matilda (48), a baker. With no wood at market, Matilda expected six coins baking and seven learning smithing. Agnes became her mentor. Alan (32), the last baker to leave, expected two coins baking and six training as a smith. There were still 366 loaves. By day 15 the bakery had 32 flour, no fuel and no bakers. All 49 residents were alive on day 20. All were dead by day 25. In the ordinary replay Alan also switched, but three other bakers remained at day 60.

## Who had the bread?

John (16) is a different John. He received a relief loaf 25,871 minutes into the slow woodland run. By the time Margaret asked him for bread, his meal count had risen from 35 to 36 and his bag was empty. The log says “request declined”. He had nothing to give. Another 79 minutes later Margaret threatened him. John fled and his trust in Margaret registered zero. The engine allows threats based on leads. We cannot tell whether Margaret saw the earlier loaf from this trace.

The next twelve “eat” entries look impossible. John’s meal count stayed at 36 and his hunger rose from 75 to 150. The engine logs a plan before travel or purchase in src/lib.rs. A failed plan gives no nourishment. Any narrative based on the verb alone would falsely describe twelve meals. Likewise, a failed request does not establish unwillingness.

## Can the village recover?

Ten starting villages with 49 residents and an idle player each. Every row replays those same villages for 60 days under experimental bread wages. Figures count survivors out of 490, excluding players. The ordinary run offers 20 new harvesting opportunities daily. Every other run starts with five. Each intervention changes only the indicated starting rule or schedule relative to slow renewal.

| Condition | Alive |
|---|---:|
| Ordinary | 490 |
| Slow renewal | 0 |
| Check cart hourly instead of every three hours | 0 |
| Outside buyer stops taking wood | 49 |
| Restore renewal after 10 days | 98 |
| Restore renewal after 20 days | 49 |
| Board makers leave ten wood in stock | 196 |
| Prevent initial foresters from retraining | 392 |
| Keep foresters and protect ten wood | 490 |

In village 2, keeping foresters alone left 49 people alive on day 50 with both bakery stores full at 32 each, zero bakers and zero loaves on sale. Five days later everyone was dead. With the wood reserve as well, three bakers remained at day 60. These interventions change subsequent histories. They demonstrate a feasible path through 60 days, without proving long-term sustainability or giving villagers the knowledge to choose that path.

A rough capacity check helps explain why. Five harvests at the usual five wood each leave 20 after one export per harvest, assuming no overflow. Eight ordinary batches using one wood and one flour each yield 104 local loaves after one export per batch. Ordinary village 7 consumed 98 meals per day on average. That leaves scope for boards, provided harvesting, milling, deliveries and baking all continue. Skill, opening reserves and overflow change actual yields. Village 7 started with 500 wood. In the slow run 250 more were cut, 155 exported, 461 made into boards and 134 used for baking. The wood balances exactly.

## Where the rules break the illusion

- The last skilled worker can leave a trade. The career rule in src/production.rs requires a nearby experienced mentor currently in that trade. Former workers cannot independently re-enter through that route. Restoring trees alone cannot restore a missing profession.
- In ordinary village 53, John (10) accepted Rose (26) and Hugh (38) as farming apprentices 15 minutes apart. Hugh completed training 569 minutes later with only 34 minutes awake and local to John. Across 20 runs, 135 of 147 completions had less than six hours of such contact. The timer in src/society.rs checks elapsed time and arrival at the workplace. It does not require supervised practice. Self-study might be reasonable. Six hours of instruction would be impossible in Hugh’s case.
- The cart moves supplies on a timer without requiring a driver. That is a reasonable simplification if the game makes no claim about who delivered them. Faster checks alone saved nobody at day 60.
- Next test a former worker returning after hearing a real offer, and distinguish attempted, blocked and completed actions in testimony. Keep the forced employment rule as a research control.

## Reproduction and limits

Run `cargo run --release --locked --example collapse` for the accounts. Run `cargo build --release --locked --example lessons`, then `target/release/examples/lessons --scene > lessons.csv 2> scene.csv`. The Observatory verifies all three files. No gameplay rules changed.

The first empty and first death columns record the first hourly observation in elapsed minutes, with zero for none. Boards counts wood used. Workers include living trainees. The training audit follows ordinary and slow runs for 30 days, sums intervals of local awake contact from acceptance to completion and checks the scheduled actor was alive before output changed. Contact does not establish teaching. Repeated histories across conditions count separately. The scene selects events involving John (16) during minutes 25000 through 27999, excluding food rumours, misdirection and starvation damage. State is sampled after each turn. Blank trust means no recorded tie. Meal counts track changes in the meal ledger on John’s turns. The scenario sample is deliberate and cannot estimate how common these failures are in other worlds.
