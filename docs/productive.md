# M64–M70 · Five coins changed Matilda’s trade

**Batch 1 is an opt-in experiment.** [Compare all 82 trials](https://zackharley.github.io/living-village/#production) or [play in Godot](observer.md). The [M63 economy](boundary.md) remains the default. The findings describe a particular set of rules, with no claim of historical calibration.

## The same carpenter on two paths

Village 53 starts at 10 am. Matilda (8) has two coins. She shares the workshop with twelve other carpenters. She misses enough shifts to consider a new trade. About 57 hours after the opening she takes an apprenticeship with Rose (15). By day seven she is a forester with 56 coins. Later she trains with Peter (21) and finishes the month as a miller with 355 coins.

In a copy of the opening we move five coins from the idle player’s wallet into Matilda’s. At 10:41 she commissions her own plane. She pays four coins up front and one for each of seven repairs. She completes 182 carpentry shifts and finishes with 315 coins. Without the gift she completes zero carpentry shifts in that month. The gift helped her stay in her trade. Her alternative livelihood paid better in this pair.

This is a controlled change to initial wealth. The playable action pays for equipment directly. It does not guarantee that a carpenter will use it. See [the event times](../results/m70/matilda.csv) and [M62 opening accounts](earnings.md).

## A second plane competes with supper

A carpenter needs one unit of wood per batch. A baker needs one unit of wood delivered with flour. In ten ordinary productive villages residents commissioned 52 extra planes, including six shared purchases. They repaired planes 392 times. When we reduced woodland renewal from 20 harvests a day to five, wood became scarce. More planes could no longer solve the shortage.

| 30 days across ten villages | Boards | Loaves | Hourly checks with no market bread | Starvation damage events | Deaths |
|---|---:|---:|---:|---:|---:|
| M63 control | 5,336 | 146,104 | 0 | 1 | 0 |
| Productive | 24,106 | 135,969 | 15 | 0 | 0 |
| Slow woodland | 11,097 | 51,345 | 2,903 | 4,839 | 436 |
| Slow woodland, board makers leave ten wood | 6,840 | 82,234 | 985 | 2,162 | 143 |
| Slow woodland, remove board input | 24,940 | 126,132 | 166 | 285 | 0 |

The ten-unit rule reduced overall losses. It still left 46 deaths in village 7, 47 in village 44, 49 in village 4 and one in village 5. Village 53 went from 46 deaths to zero. The rule keeps wood out of board production. It does not set aside a physical delivery, protect wood from other uses or ensure a baker is available. Removing the board input is a diagnostic. It restores an unrealistic source of boards.

This experiment exposes dependence on the food chain. The engine still pays wages from one treasury, buys exports automatically and treats bread as the main food. Fish cannot substitute for a loaf. A simulated death toll cannot tell us the mortality rate of an actual medieval village. Check delivery delays, other food sources and how apprenticeship decisions affect availability of essential workers before tuning the woodland.

## What each milestone adds

| Milestone | Executable rule | Scope |
|---|---|---|
| M64 Recipes | [Definitions](../data/recipes.json) specify workplace, batch size, materials, optional reserve and optional natural resource. Stock is checked before consumption. | Seven primary products use the definitions. Milling and baking retain the existing grain, delivery and closure rules. The twelve main occupations and their usual sites remain fixed. |
| M65 Resources | [Woodland, fields and fishing](../data/resources.json) have initial quantities, capacity and daily renewal. A successful harvest consumes one opportunity. | Growth is applied lazily on the next work attempt after midnight. No seasons, parcels or disputed land titles yet. |
| M66 Equipment | Commission a workshop plane for four coins, one iron and one wood. After 24 uses a repair costs one coin, one iron and one wood. | The workshop supplies materials from pooled stocks. Fabrication is instantaneous. Only new planes use this lifecycle. The original plane and smith’s hammer retain their earlier rules. |
| M67 Rights | Only the owner or named partner may use a new plane. One worker holds it until the next turn, movement, interruption or death. Title passes at estate settlement. | New planes stay at the bench. The original plane still supports carrying, permission and theft. |
| M68 Skills | Residents start at 12 practice points in their opening occupation. Completed shifts add one. Below 12, output falls by one with a floor of one. From 100, every fourth practice level earns a bonus unit. | A new apprenticeship requires an experienced local contact. Training takes at least six hours and a visit to the workplace. The mentor need not attend the whole course. |
| M69 Work choices | After six delays, a worker at market can ask a present, awake, experienced worker in one of six trades. Prefer the trade with lower visible stock. A seven-day cooldown limits repeated changes. | The worker knows personal delays. Contacts apply their own eligibility and trust thresholds. The earlier shortage training rule and odd jobs still operate. Apprenticeship counts include only the new decisions. |
| M70 Investment | After two delays a carpenter can commission a plane with at least five coins. Two eligible local carpenters can pay two each when the proposed partner trusts the applicant and each keeps a coin. An owner or partner can pay for repair. | Prices, minimum savings and willingness are heuristics. No forecasting of returns, resale, credit market or private firm accounts. |

The [Rust implementation](../src/production.rs) runs inside the normal calendar. The [finite model](../spec/WorkshopCapital.tla) checks wood and wear conservation and exclusive use for two authorized workers and an outsider. It cannot prove that the broader economy is sustainable.

## Other experiments

- With the new mentor rule disabled, village 53’s Matilda spends four coins on equipment, completes 90 carpentry shifts and ends with 151 coins. Existing shortage training remains available. Across all ten productive villages we counted 116 new apprenticeship starts in a month. Review repeated switching before accepting that rate.
- Disabling new investment leaves 4,156 boards across the ten villages, compared with 24,106 under the productive rules. Check downstream changes too. Baking also changes as labour moves and wood goes to other uses.
- The [pottery definition](../data/pottery.json) gives delayed workshop workers a second task. A shift consumes one clay opportunity and one wood, creates two pots and pays one treasury coin. The trial supplies 40 initial clay opportunities with eight renewing daily. Workers made 1,112 pots across ten villages. A separate test substitutes tiles without changing the decision loop. Additional products accumulate in a separate store. Selling them, new occupations and new map locations still need engineering.
- Village 9 has one smith. We trigger a natural death at opening. Iron output falls from 480 units to zero. No experienced smith remains to teach a replacement. Old stocks support some repairs. The death is included in the reported total.

## Reproduction and accounting

Run from the repository root with Rust 1.85.1. The Observatory builder replays the study and verifies both files.

```sh
cargo build --release --locked --example productive
target/release/examples/productive --trace > /tmp/production.csv 2> /tmp/matilda.csv
cmp /tmp/production.csv results/m70/production.csv
cmp /tmp/matilda.csv results/m70/matilda.csv
```

[Trial source](../examples/productive.rs) · [Results](../results/m70/production.csv). Seeds 53, 9, 7, 44 and 0–5. Eight matched conditions per seed plus one wealth intervention and one removal. The M63 warmup is shared. The new rules start after staging. All trials use an idle player and the ordinary external buyer. The control differs in several ways from the productive case. Compare individual changes to the productive case, and both slow-growth interventions to poor_woods.

Each row gives cumulative values through day 1, 7 or 30 and ending stocks. Do not sum checkpoints. Blank fields indicate inapplicable metrics. The reserve case removes the wood input. The priority case keeps the ten-unit floor. Wood denials count failed board input checks. Wood used covers new recipes, manufacture and repairs. Bakery consumption remains in the original input ledger. Empty hours count hourly market snapshots with no loaves. Gaps count living NPCs with hunger at least 110, no personal bread and insufficient money for an available loaf. Empty shelves cannot generate a gap. Starvation hits count damage events observed per turn. Deaths include every cause.

At each hour the study reconciles the twelve market goods including inventories and stores, plus total money. Checkpoints verify woodland balance and plane service life. Tests cover access, input rejection, regeneration, training, replay during a shift and player sponsorship. The separate craft store is outside the twelve-good trade ledger.
