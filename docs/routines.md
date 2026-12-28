# M27 • Why did Agnes go six days without a meal?

Agnes, a carpenter in village 53, ate at 09:14 on day 186 and had no money left. Ten times she failed to get food. At each attempt the stall had at least 450 loaves. On day 192 she earned two coins at 07:12. A loaf cost one. Her next meal was at 21:49, six days, twelve hours and 35 minutes after the first.

## What went wrong

A failed meal sets stress to 90. Above 82, a villager without bread scores eating at zero even after earning money. In src/tasks.rs, stress recovery discards fractions of a point on each update. Four ten-minute units together remove one point. Four separate one-unit updates remove none. At 08:17 Agnes had maximum hunger, two coins, stress 84 and a meal score of zero. That score stayed at zero through the afternoon. At 21:35 stress was 80 and the meal score was 316.

This explains the low priority of food after payday. It does not explain every missed meal. A separate path in src/recovery.rs allows someone looking for the plane to buy and eat in a turn that ends with another label. Counting only turns labelled “eat” initially overstated Rose’s gap in village 178. The corrected audit includes 72 such hunger resets in the current sample.

## Other cases to investigate

- **William, village 16, actor 2.** On day 195 he encountered 46 delays between 07:11 and 17:01. Thomas had the plane at the start and Edith 39 had it at the end. Preparing for the same job again and again occupies a working day. Test whether a visible queue or another job reduces time lost.
- **Peter, village 48, actor 21.** He slept from 18:28 until 09:16. Four sleep turns ran together. Sleeping resets fatigue at the start, then elapsed sleep adds fatigue at the next turn. The night bonus can also trigger another full sleep period just before dawn. Test waking near dawn separately from changing fatigue.
- **Alan, village 77, actor 11.** At 09:20 the next day Alan missed a meal with 500 coins. In a replay without the player’s purchase Alan ate. Margaret in village 48 was the only other neighbour with a recorded difference in the purchase test.

## How common was this?

| Screen | Current game | Older rules |
| --- | ---: | ---: |
| At least 48 hours without eating | 229 | 1,232 |
| Three failed meals before eating again | 231 | 1,239 |
| Severe hunger with food affordable but stress suppressing eating | 619 | 1,725 |
| At least 20 consecutive work delays | 1,186 | 0 |
| At least 12 hours of sleep per day on average | 2,518 | 0 |
| At least ten days total at or above 120 hunger | 34 | 896 |
| At least 24 hours without changing sites | 0 | 0 |

Each cell counts people once. Screens overlap. Every person in the first row of the current game was a carpenter, out of 1,194 carpenters. Of 4,354 failed meal attempts, 4,089 occurred with stock but too little money and 265 with no stock. There were 47,055 decisions across 619 people where hunger was at least 120, personal bread was gone, stress was above 82, food scored zero, the stall had stock and the villager could afford the current price. The audit sees the stall even if the villager cannot. These decisions are repeated observations, not independent crises.

## Method and limits

- Use seeds 0–199, 49 NPCs each, a stationary player and the calm workshop opening at 10:00 on day 181 in the app. Observe 30 days. The current model shares World::playable with Godot and processed 15,955,935 NPC turns. The historical mode uses World::new and the old timing for 3,516,897 turns. This comparison reruns earlier rules from the same seeds. Warmup, travel and turn duration differ. More short turns allow more retries. Neither a causal attribution to a single milestone nor an estimate of typical player experiences follows.
- Durations use intervals between an actor’s scheduled turns, including opening and closing fragments. Other actors can change money between those observations. Hunger is the recorded value. A turn labelled visit does not prove contact. Site changes exclude movement at the workplace. The audit cannot validate animation, obstacles or crowd collisions.
- A meal is an eat turn or another turn resetting positive hunger to zero. Gaps include the observed portion at either boundary. A work streak allows gathering materials between delays. The failed meal counter resets on eating. Empty stock takes priority over lack of funds. Thresholds are exploratory review prompts. Two hard checks reject blocked ordinary work or failed meals with personal bread or affordable stock at the market. Neither fired.
- In separate runs, walk the M26 route and try one immediate purchase in each seed. The M26 paired forecast compares buying with waiting for the same minute, then staying put for 24 hours. The five measures are activity, site, destination, hunger and health. Of 199 purchases, 197 showed no such difference and two changed a meal. Village 128 offered no purchase. No conclusion about later effects follows.
- Rust collects metrics and Python groups them, selecting the largest value per triggered screen, ties by seed then actor. The review here used the recorded histories and source code. CI regenerates evidence and checks its digest without model calls. It cannot judge plausibility on its own.

## Reproduce and review

Run `cargo run --release --locked --example routines` for all 200 pairs. Pass `-- 10` for a smaller trial or `-- 53 33` for Agnes’s full current history. Minute zero is 10:00. Decision scores are refreshed only on decision turns. The order is sleep, eat, work, visit, report and seek. Run `python3 observatory/build.py` for the full publication.

[Individual records](../results/m27/people.csv) · [Thresholds and selected turns](../results/m27/routines.json) · [Player comparisons](../results/m27/purchases.json)

A future fix should preserve fractional stress recovery across short turns and test equal elapsed time split different ways. Replay Agnes with the same initial state and compare food choice after payday, unpaid delays and meal gaps across all seeds. Separately test whether adding a second usable bench or alternate paid work helps. No policy change was made in M27.
