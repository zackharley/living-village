# Who ate the last loaf?

Margaret, the village reeve, had 489 coins when she went to the stall at 07:08. A loaf cost three. She went hungry because the seller had run out of bread.

We wanted to know whether the player’s purchase the previous morning had made a difference. In village 48 we stopped at the counter and ran the next day twice. In one run we bought a loaf at 10:02, leaving seven on the stall. In the other we waited for the same minute and left all eight there. We stayed at the counter in both runs.

| The next morning at 07:08 | Margaret’s meal | Coins left | Hunger after trying to eat |
| --- | --- | ---: | ---: |
| We bought a loaf | Missed | 489 | 73 |
| We waited | Ate the last loaf | 486 | 0 |

Margaret was the only villager whose routine or condition differed on our checks. We looked for a village where the purchase affected a meal, so this example cannot tell us how common that outcome is.

## Why didn’t I see this in village 7?

Our purchase in the starting village left 497 loaves. There was plenty of bread and the price held at one coin. In a separate test we gave Thomas, the carpenter, a coin at the workshop. He already had nine. The gift brought him to ten and raised his trust in us from 40 to 50. Neither action changed a tracked routine or condition within a day.

## Reproduce the comparison

Run `cargo build --release --locked` and `python3 observatory/field.py`. Compare the output with [the M26 record](../results/m26/field.json). The walk uses 30 frames south, 150 east and 130 north at 60 steps per second. The gift starts in a separate session. Each comparison skips just the chosen action. It checks activity, site, destination, hunger and health once per village minute for 24 hours. The count excludes balances, trust and changes between checks.

The forecast assumes you stand still. In actual play F3 also shows a second comparison that repeats your movements until your next completed action or one day passes. That comparison can diverge from the forecast. A change in someone’s trust might affect a later conversation even if their routine stays the same today.
