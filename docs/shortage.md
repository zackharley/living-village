# Why did Thomas try to steal from William?

At 19:22 in village 7, Rose (17) gave William a loaf. The following morning Thomas asked William for bread at the market. William gave him nothing. At 08:59 in the workshop, Thomas tried to steal from William and failed. We know Thomas had a food lead and remembered a refusal. We cannot tell from the failure alone whether William still had bread.

[Compare villages](https://zackharley.github.io/living-village/#shortage) · [Village 7 encounters](../results/m39/dispute.txt) · [All 900 runs](../results/m39/shortage.csv)

## How the same 60 loaves changed hands

Each row covers 100 villages of 49 NPCs, starting at 10 am. All counts cover 72 hours except the final column. A person who ate once counts as fed. The player stays idle.

| Opening information | Never ate | Gifts | Thefts | Threats | Surrendered loaves | Nonfatal attacks | Killings | Dead after seven days |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| No announcement |2172|1256|404|2323|331|350|2|2812|
| Everyone witnessed |2097|1239|432|2302|365|360|2|2761|
| Five witnesses |2151|1236|424|2411|334|363|1|2823|
| False rumour |2159|1267|390|2384|339|332|0|2807|
| Concealed meals |2530|1818|0|0|0|0|0|2913|

Ten people each receive six loaves. Their IDs rotate by seed. There is no further supply. The opening memories are staged inputs. In the quiet case, neighbours can later see someone eat. In the concealed case meals leave no visual clues. Trusted neighbours can still ask blindly and share. Coercion requires a lead, so its disappearance under concealment follows directly from the rules. The distribution of meals is an outcome. The model checks that meals and remaining inventory account for all 60 loaves in each run.

The false rumour names the first nonrecipient after the ten owners. Everyone except that person and the named source starts with the same inaccurate report. The target faced 55 demands or theft attempts compared with 51 without the rumour. Those attempts occurred in 25 versus 26 villages. This is weak evidence for any general effect. The target may later acquire bread. Six thousand one hundred and eighty failed theft attempts after public distribution suggest villagers act on stale leads too readily.

## How decisions work

M33 remembers up to twelve leads from local purchases and meals. Confidence falls by one every twenty minutes. M34 relays claims during local conversations. Trust limits confidence and the original time survives retelling. Dishonest speakers sometimes substitute an acquaintance. The experiment counts messages even when a listener already has stronger evidence.

M35 retains a meal goal from hunger 80 until hunger drops. A hungry person checks nearby leads, remembers refusals for eight hours and tries other nearby sources first. Ordinary requests and market behaviour remain available. There is no search for a distant owner. M36 starts a damage timer at severe hunger. After 24 hours the NPC loses ten health, then ten every twelve hours until fed. This is a deliberately fast game rule. Nobody died by hour 72 in total famine. All 4,900 died by day seven. Nobody died with normal supply.

M37 weighs elapsed need, failures, self-interest and confidence against honesty, empathy, ties and nearby witnesses. A detected attempt costs trust. Inventory is checked only during settlement. M38 allows forceful villagers to threaten, the target to resist and the aggressor to strike. No automatic victory or food transfer follows a blow. Under public distribution Agnes (39) killed John (14) at the market in village 5 and Matilda (26) killed Rose (36) in the forest in village 32. Both victims resisted first.

## Reproduce M39

Run `cargo run --release --locked --example shortage` or `cargo run --release --locked --example dispute -- 7 public`. The latter filters events to food encounters and violence, in order. The first actor in a declined request is the applicant. The numbers distinguish namesakes.

The other four trials compare ordinary supply, one loaf left per baking shift, existing reserves alone and no food. Bakers are still paid. The experiment removes output before another actor can buy it. Counts of attacks and killings cover all causes. Death totals include hunger. The accused column counts demands and theft attempts directed at the same roster position across conditions. Event counters read each turn before the log expires. The M32 comparisons use the earlier model. M33–38 are incremental engine builds and share this combined study.

Claim.tla checks a small single-loaf transfer after a local refusal and Fasting.tla checks bounded health loss. Neither proves the full planner correct. The score weights and damage rate need playtesting. Next, distinguish seeing someone eat their last loaf from seeing a full bag.
