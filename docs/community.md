# Why did William leave?

In village 44 the player killed Thomas, a carpenter, at 10 am. William worked for Thomas and witnessed the killing. In M50 he froze for ten minutes and then stayed in the workshop until 12:34. The engine scheduled his next decision for the end of his shock. It skipped an encounter with Agnes, a carpenter who shared his home.

In M60 William warned Edith at 10:10. At 11:02 Agnes entered. A minute later William warned Agnes and set off for home. William still felt unable to work. The simulation records a warning and a departure. It does not establish that Agnes comforted him or walked home with him.

[Compare the villages](https://zackharley.github.io/living-village/#society) · [Village 44 events](../results/m60/events.csv) · [600 trials](../results/m60/cohort.csv) · [M50 study](society.md)

## Who took responsibility?

At 12:50 Alan, a 62-year-old carpenter, decided to collect Thomas’s body. Alan removed it at 13:30 and reached the chapel five minutes later. Agnes independently went to collect Thomas and found the body gone. Nobody had told her what Alan had done. John, a priest, buried Thomas at 14:46.

Thomas rented a room in a cottage headed by a different Alan, a 30-year-old reeve. Hugh, a 51-year-old carpenter, and Peter, a 17-year-old priest, also lodged there. Peter had inherited in M50 because the simulation encountered his name first. This time Hugh inherited when Alan removed the body. Among Thomas’s housemates Hugh was an adult in the same trade. Hugh did not need to employ every carpenter to let someone use the plane.

Edith finished cleaning on day three at 05:29. She made the first boards at 07:33, 45 hours and 33 minutes after the murder. Replaying the same killing without visible blood changed nothing about William’s departure. The first boards came 17 minutes sooner. No cleaning was required in that replay.

## How did Matilda afford bread?

Matilda was one of thirteen carpenters in village 53. Only one person could use the bench at a time. In M50 she had two coins at the start, earned 19 market wages and completed 18 carpentry shifts before dying on day 46. The market still had 456 loaves. Her ambition score of 17 kept her below the old hiring threshold of 20.

Now hunger can outweigh low ambition. A penniless villager can also look for market work sooner. The market offers one paid shift every three hours instead of six. Over 90 days Matilda completed 45 carpentry shifts and earned 65 market wages. She received two relief loaves and took no starvation damage. These totals cover different lifetimes. They cannot isolate which change kept her alive.

## What failed elsewhere?

We started 100 villages from the same staged populations under both rule sets. Ordinary runs lasted 90 days. The two murder variants lasted seven days. Each killing took place at 10 am with an idle player. The only difference between the two murder variants within an edition was visible blood. Village numbers are seeds. Numbers after names distinguish namesakes.

| Trial | M50 | M60 |
|---|---:|---:|
| Deaths across 4,900 residents in ordinary runs | 1 | 0 |
| Villages producing boards after a bloody murder | 97 | 98 |
| Median time to removal among completed removals | 49 h 22 min | 2 h 09 min |
| Median time to first boards among workshops that resumed | 50 h 16 min | 45 h 08 min |
| Villages burying Thomas after a bloody murder | 99 | 96 |
| Other deaths in the bloody murder runs | 5 | 3 |

In villages 34 and 68 nobody collected Thomas. Only William in 34 and William and John in 68 had a direct memory of the scene. None qualified under the current willingness rule. In villages 25 and 75 Thomas reached the chapel but there was no priest. The village has no substitute funeral duty. These failures deserve separate tests before adding new professions. In ordinary M60 runs only nine earlier requests resulted in a recorded follow-up gift. There were 845 refusals, including repeated requests. The follow-up count is not a unique-person success rate.

## Reproduce the comparison

Run `cargo run --locked --release --example community -- 100 > /tmp/cohort.csv` then `cmp /tmp/cohort.csv results/m60/cohort.csv`. The default quick study runs village 44 and 53 plus murder variants in 0–9. The Observatory rebuild checks those 52 rows against the larger study. Standard error from the compiled example carries the opening household roles and selected transitions in 44. Each row reports elapsed minutes. Zero in a milestone time column means no observed transition, including cleaning when none was needed. M50 combines removal and burial. The departure measure is the first observed trip by William after staging. Requests count refusals. Matilda columns apply only in 53. Market counts include shifts with a net coin gain. Deaths include Thomas in murder runs.

M51 was diagnostic. M52–M60 ship together. The new rules apply at the playable opening after the same 180-day history. Historical experiments retain their old behaviour. The tests check a mid-task save, witness knowledge, hunger, staffing and local help. The bounded Aftercare model checks ordering and a single heir. It cannot guarantee anyone volunteers or prove that the Rust implementation conforms.

## What remains simplified?

Household positions use age, wealth and seeded ties. They do not reconstruct marriages, ancestry or earlier household history. A trade match can still transfer property to a lodger. There are no wills, appeals or negotiated wages. The bench has two employee slots. A market job spends a treasury coin. A more frequent opening is an economic design assumption. Long-term funding needs testing. Grief still has a timer. Visible blood adds three hours to avoidance. A single volunteer can transport a body, and no official secures the scene. The unmarked killing is an experiment, not a new player attack. Camera framing and character animation do not depict every simulated action.
