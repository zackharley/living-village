# M18 • Two workers and one market

[Run the experiment in Observer](observer.md). A smith needs a working hammer to make iron. A carpenter can work without the original plane for one shift with a purchased kit. Both buy from the same tool stock and can apply for the same one-coin job.

## What a one-coin advance changes

We ran four setups for seeds 0 through 99. Each starts with 50 residents after 180 days, at 10:00. We assigned person 5 to smithing, wore out their hammer, removed their spares and gave the player custody of the plane. Both applicants start at market with low hunger and fatigue, high risk tolerance and low sociability. This controls preferences so both value tools. The first application happens at 10:05, the other at 10:10. We checked work and repayment at 11:10.

| Setup | Only William bought | Only smith bought | Both bought | Neither bought | William hired | Smith hired |
|---|---:|---:|---:|---:|---:|---:|
| Last tool kit | 38 | 36 | 26 | 0 | 36 | 38 |
| One day job | 15 | 11 | 0 | 74 | 49 | 51 |
| A trusted smith | 0 | 78 | 22 | 0 | 78 | 0 |
| Credit refused | 100 | 0 | 0 | 0 | 0 | 100 |

In the first pair both workers have 15 coins. The queue order varies by seed. Starting tool stock is one or zero. In all 26 runs where both bought a kit, new production replenished the market. The other residents continue acting between applications. With an empty stall, one worker always took the job. The other sometimes found tools by the time they applied.

In the credit pair the smith goes first with two coins. One kit costs three. Margaret is present. Her trust in the smith is the only input changed between these runs, from 80 to 20. All 100 trusted smiths obtained the advance and repaid it from wages within the observation window. All 100 refused smiths took day work. This measures the effect of crossing a consent threshold under controlled conditions. It gives no estimate of how often strangers lend in ordinary village life.

## Regression studies

The [seven-day study](../results/m18/plane.json) found mean village production of 45.06 boards with the plane available, 31.54 withheld and 45.06 immediately returned. The M17 withheld figure was 20.88. Multiple rules changed, including access to day work and the 180-day history, so that difference cannot be attributed to credit alone. We also reran [the three carpentry setups](../results/m18/planning.json) and [the workshop door comparison](../results/m18/workshop.json).

## Reproduce

Build with `cargo build --locked --release`. Run `python3 scripts/market_study.py` to print [the market counts and individual runs](../results/m18/market.json). Run the same command with plane_study.py, planning_study.py and workshop_study.py for the regressions. The market script checks that purchases fit the initial stock plus net tool deliveries and that the two applicants never claim the same opening.

## Cost check

On the Linux build host, median wall time for 25 sequential Observer requests to generate seed 7 in Daily life after one warmup was 14.8 ms on M17 and 15.6 ms on M18. Each request includes 180 days, 50 residents, response transfer and Python JSON decoding. Host load varied substantially during compilation. These figures are a smoke check, not a reliable estimate of the overhead on a Mac.
