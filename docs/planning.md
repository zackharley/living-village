# M17 • How much work can the village recover?

[Try the three scenarios in Observer](observer.md). William wants to earn a wage. He can recover the original plane, borrow it with permission, buy a kit for one shift, take paid day work or rest. The plan is specific to carpentry.

## First 90 minutes

Each setup uses the same 50-person village per seed after 180 days. At 10:00 we stage a failed shift and vary who has the plane and where it is. Each cell counts seeds in which William took the action at least once. A loan and a resumed shift can occur together.

| Placement | Began search | Resumed shift | Borrowed | Bought kit | Took day work |
|---|---:|---:|---:|---:|---:|
| Market floor | 100 | 97 | 0 | 0 | 3 |
| Player at market | 100 | 0 | 0 | 0 | 100 |
| Margaret at workshop | 100 | 80 | 80 | 0 | 20 |

No William bought a kit in this short window. A separate regression test varies available cash while fixing preferences and need levels to exercise both purchase and day work. One kit consumes a unit of market tools and allows one shift. The original plane keeps its identity and owner. Day work transfers one coin from the treasury and creates no permanent employment relationship.

## Seven days of production

In a separate paired test the player walks to market in all three branches. Each branch starts from the same snapshot for that seed. We measure the change in total village boards over exactly seven days, including travel.

| Plane treatment | M16 mean boards | M17 mean boards |
|---|---:|---:|
| Left on bench | 44.78 | 44.78 |
| Carried away and kept | 0 | 20.88 |
| Picked up and immediately returned | 44.78 | 44.78 |

With the plane withheld the village retains about 47% of normal production. This measures all carpenters over a week. It does not imply that William personally returned to the bench in the first 90 minutes. See the [M16 baseline](plane.md).

## Reproduce

Run from the repository root. Each study uses seeds 0 through 99. The third reruns the workshop door comparison as a safety regression.

```sh
cargo build --release --locked
python3 scripts/planning_study.py
python3 scripts/plane_study.py
python3 scripts/workshop_study.py
```

Saved runs include [William’s actions](../results/m17/planning.json), [production](../results/m17/production.json) and [workshop responses](../results/m17/responses.json).
