# M16 • One carpenter’s plane

The Plane tab in Observer follows one shared tool from day zero. Try the [step-by-step experiments](observer.md). The tool is separate from generic market tools. It can rest on the bench, lie on the floor, travel with a holder or be in use. The title follows the existing household estate rules. In the absence of a qualifying heir it stays with the deceased estate. Anyone with physical access can handle the tool. There is no automatic theft verdict.

## What the sandbox predicts

In the staged seed 7 workshop Thomas holds the plane. Killing him drops it at his station. William notices it before fleeing. John 16 inherits it during estate settlement. The plane stays on the floor. A closed door blocks William’s inspection from the stockroom. With the door open he can discover the object without taking possession.

## Paired experiment

Build with `cargo build --locked --release` and run `python3 scripts/plane_study.py`. For each seed from 0 through 99, start at the calm workshop on day 180, return the plane to the bench and save. In each branch the player walks to the market. Measure new boards exactly seven days after the fork. The recovery branch returns the plane immediately before departure.

|Plane state at departure|Seed 7 boards|Mean boards over 100 seeds|
|---|---:|---:|
|Available on bench|42|44.78|
|Carried away|0|0|
|Picked up and returned|42|44.78|

[Individual results](../results/m16/production.json) show 38–52 boards with the tool available. Recovery matches the untouched branch in every pair. Zero output when removed follows directly from the single-tool constraint. This is a dependency test. The simulation has no replacement supply or alternate production method yet.

The [M15 perception experiment](workshop.md) repeated with the new economy yields the [same aggregate response counts](../results/m16/responses.json). Background movements can differ as competition affects pay before the scenario begins. The seed 7 film fixture was regenerated from the CLI.

## Implementation limits

Work produces goods and pays wages at the start of a successful shift. The worker keeps the tool until the next scheduled turn. Interruptions can drop the plane but do not reverse output already credited. A failed attempt pays nothing. The inspector counts blocked attempts separately. Hand positions, the work stroke and small floor offsets are visual approximations. The object has no simulated rigid-body physics. NPCs can recover a reachable plane during carpentry. They do not yet seek out a missing plane, ask to borrow one or procure another.

## Warmup sensitivity

At seed 9021, control, day 180 10:00, the market starts with 0 bread in M16 versus 13 in M15. Cumulative bread output was 5,586 versus 5,600, with one baker in each case. This comparison does not isolate why the baker’s routine changed. Reproduce with each revision’s `bin/village dump 9021 control 0`. The shortage action correctly refuses an empty market. A 90-day clock and snapshot smoke check across ten setups on seeds 7, 28 and 9021 passed when bread removal was conditional on positive stock.
