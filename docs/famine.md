# Would William steal a loaf?

In village 7 William normally ate six times in three days. With the stall empty and no bread in anyone’s pockets, he tried to eat 31 times and asked neighbours for bread ten times. He never ate. When ten other people started with six loaves each, William ate once. His neighbours gave away 18 loaves between them. Nobody attacked anyone or stole anything.

[Compare the five versions of each village](https://zackharley.github.io/living-village/#famine) · [Download the observations](../results/m32/famine.csv)

## What happened across 100 villages?

Each row covers the same 4,900 villagers over 72 hours. A person who ate just once counts as fed here.

| Available bread | Meals | People who never ate | Requests | Loaves shared | Attacks | Thefts |
|---|---:|---:|---:|---:|---:|---:|
| Normal |29,421|0|64|0|0|0|
| One new loaf per baking shift |12,253|306|23,472|42|0|0|
| Existing personal stores only |45|4,855|40,864|0|0|0|
| Six loaves each for ten people |6,000|2,522|32,545|1,811|0|0|
| None |0|4,900|40,937|0|0|0|

When ten people controlled the food, 3,901 villagers were at least once very hungry, empty-handed and close to someone carrying bread. The simulation can see the contents of both inventories. The hungry person may have had no idea who had a loaf.

The zeroes reflect limits in M32. In src/lib.rs the player can steal a coin. Villagers have no decision to take bread or coins by force. A villager can strike a suspected culprit during a confrontation. Hunger alone never authorizes that attack. The only food villagers eat is bread. They take no starvation damage. Even with no food, villagers kept working. We recorded 144,009 turns labelled work or market labour, compared with 101,644 normally. These are activity counts, not hours or productivity.

## How to reproduce

Run `cargo run --release --locked --example famine > /tmp/famine.csv` on M32 with this study installed. Compare with `results/m32/famine.csv`. The example clones the playable calm opening at 10 am after warmup, seeds 0 through 99. The player stays idle. Every shortage clears market bread at the start. The first two shortages preserve personal stores. In the uneven case we replace personal stores and rotate ten recipients through the roster starting at person 1 + seed modulo 49. The last case clears every store. After each turn the experiment removes any increase in market bread before the next turn, leaving one new loaf in the reduced supply case. Bakers still get paid. This models losses after production and allows prices to respond.

The event counter reads every new event after each turn before history expires. Attacks exclude killings, which were also zero. A meal is an eat turn or a fall in hunger. Failed meals are turns labelled no food. Requests and gifts use differences in the aid counters. Hungry counts people reaching 120 on their own turns. Near carrier counts distinct people starting a turn at hunger 120 or higher with no loaf and a local NPC carrying one. It includes people who previously had bread. William is person 2. Each row includes his separate counts.

The next question is what a desperate person can actually observe. Can William see someone buy bread, ask that person for help and remember a refusal? Giving him access to everyone's inventory would make the experiment misleading.
