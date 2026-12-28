# Workshop experiment • M14 and M15

In Observer, pick seed 7. Run Witnessed killing and Closed door from New village. Compare William’s Profile and Decisions before running the clock. To see the route separately use Workshop • calm, View, Home and Shut.

|Seed 7 at 10:00|Open|Shut|
|---|---|---|
|Stockroom to home|36 minutes through the bench room|42 minutes via the yard|
|Knowledge|Saw the player kill Thomas|Heard a crash, no identified victim or suspect|
|First response|Flee|Call for help|

William reaches home at 10:36 and reports at 11:01 in the open case. A route preview describes a possible trip. The closed case does not force him to take that trip.

## Paired study

After building, run `python3 scripts/workshop_study.py`. The [recorded counts](../results/m15/responses.json) compare the first response for each seed from 0 through 99. The door changed the response in 49 pairs.

|First response|Open|Shut|
|---|---:|---:|
|Flee|44|1|
|Freeze|49|70|
|Call for help|1|29|
|Report immediately|6|0|

Each pair starts with the same seed and staged participants. The door affects sight, contact and travel cost together. These counts measure the rules with their current weights. They provide no estimate of actual human behaviour. Report immediately is the initial choice, distinct from filing a report on arrival.

## Scope

The valley generator bakes half-metre routes from building footprints and selected obstacles into visual/streets.json. Rebuild the Rust executable after regenerating the layout with tools/build_valley.py. Rust supplies timed waypoints for the 30 sites in the 50-person scene. Godot interpolates positions and follows the terrain. The clock still uses seeded road costs. The yard detour adds six simulated minutes by design.

The workshop uses fixed work stations, a partition, a door and two exterior exits. Sight tests intersect solid segments. A fatal incident can produce an anonymous crash audible within six metres, reduced by 1.5 metres across a shut partition and one metre for sleepers. These thresholds are tunable assumptions. Body discovery checks visibility separately. Travellers do not perceive incidents en route. Other buildings use site-level perception. There is no continuous collision physics, facing cone, general sound propagation or NPC door operation yet.
