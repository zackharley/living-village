# What changed after Thomas died?
Seeds 0–999 each generated 50 residents and advanced 180 days plus ten hours. Five branches then ran seven days each. The final build reproduced all 5,000 JSON lines byte for byte. See [raw records](../results/sweep.jsonl.gz) and [summary](../results/outcomes.jsonl).

|Workshop intervention|Runs with reports|Player named|Other suspect named|Mean informed NPCs|Mean change in boards|Mean change in Thomas's household coins|
|---|---:|---:|---:|---:|---:|---:|
|Alive|0|0|0|0|0|0|
|Alone|1000|438|0|47.99|−52.41|−37.79|
|William present|1000|918|122|47.98|−52.03|−37.91|
|Natural death|1000|0|0|47.99|−52.41|−37.77|
|Alone and concealed|319|149|0|15.07|−36.77|−37.86|

Reports can coexist and name competing suspects. A report is a filing at the hall. Informed counts NPCs with at least one belief. Changes compare with the same seed's staged living branch. The mortality branches lose production even when deaths go unreported. Concealment reduced identification in aggregate. These experiments omit its costs and do not establish a dominant strategy. The broad spread of news about visible bodies suggests excessive mixing. Shared meeting places and repeated exchanges warrant separate tests. Evidence and sight errors use assumed rates, so identification frequencies are sensitive to calibration.

## One recorded chain
In [seed 7](../results/trace.jsonl), resident 36 saw the body at the workshop 295 minutes after the killing. At the tavern, resident 10 learned of it from 36 with confidence 52 and no suspect. Later, reporting scored 109, eating 108 and visiting 107. After 16 minutes of travel, resident 10 filed report 38. The links trace recorded inputs. They cannot show whether a different conversation would have produced the same decision.

## Controlled sensitivity
The [paired probe](../results/paired.jsonl) repeats the witnessed case twice per input per seed. Moving William's courage from 0 to 100 changed his reporting from no to yes in 493 pairs. Setting his affection and obligation toward Thomas together from 0 to 100 changed 159. Editing his initial belief confidence from 5 to 100 immediately after witnessing changed 232. No reverse switches occurred. The confidence edit leaves the initial emotional response fixed. These extreme interventions establish sensitivity of this model, with no claim about historical behavior.

The sweep checked that bystanders outside the staged workshop had no immediate beliefs and each surviving NPC made a later decision. The longest identical choice streak was four. Longer cycles and every possible leakage path remain untested.

## Performance
Single release runs, seed 7, AMD EPYC 9V74, two CPU quota, rustc 1.85.1, ordinary routines without a murder. [Profile](../results/profile.txt) gives exact timing, compiler, serialization rate and separate JSON sizes. Workloads differ in duration. Avoid extrapolating to a million residents.

|Population|Days|Days per second|Steps per second|Snapshot bytes|
|---:|---:|---:|---:|---:|
|50|3650|15121|8.87M|102485|
|100|180|6462|7.65M|205295|
|1000|30|461|5.45M|2071081|
|10000|3|20.7|2.22M|11516815|

The ten-year run completed with annual cash checks in the regression test. An earlier unfunded wage rule drove the treasury to −560909. Outside sales and a funding guard now keep it solvent. Treasury growth still needs calibration. No birth or age progression was tested.

Inline Person size was 376 bytes. The [heap probe](../results/memory.txt) measured 2703 requested live heap bytes per resident after a witnessed death at 50 people. It includes shared simulation allocations and excludes allocator overhead, stack, process runtime and inspector copies. Its larger populations have shorter histories. Reusing activity strings reduced routine allocation calls from [118524](../results/before-memory.txt) to 13099 over 105474 steps, with 257 more live bytes before the intervention. The 50-person event log grew from two JSON bytes in routine play to 29800 after the case. See [Criterion quick samples](../results/criterion.txt) for isolated initialization-day, evaluation, serialization and history costs. Cache counters were unavailable. Profile occupancy-vector removal in crowded markets and queue churn next.

## Verification and open work
Ten executable tests passed, including generated calendar comparisons, snapshot replay, private output and single settlement. The seed 7 replay hash matched at 002ea36a00f9f9dd. The browser test exercised staging, stepping, saving, replay and restoration. [TLC results](../results/models.txt) cover nine small models under weak fairness. They do not verify Rust. Cross-model composition, general noninterference, and generated TLC-to-Rust trace comparison remain open.

M0–M3 have a working foundation. M4–M11 have executable demonstrations with gaps. Reasoning uses six alternatives and short plans. There is no explicit alive proposition, missing-person search, witness intimidation, contested succession or full investigation process. Occupations have limited supply chains, debts lack individual creditors and households aggregate rather than pool finances. The player has no automatic needs cycle. Event history omits routine transactions and detailed score contributions. The inspector has clickable causal links and directed ties, with no general graph layout or persistent branch library. Long-lived evidence can reference evicted events. Scale tests use one shared market. Validate richer contact networks, economic explanations, clock-bound player actions and historical provenance before expanding the world.

The chronicle smoke test checked the seed 7 witness report (event 65) back to William's observation, then tested all five branches and three filters at widths of 375 and 1200 pixels in Chromium. A seven-day export includes the shared prehistory simulation and five separate continuations. Only retained events are available for narrative reconstruction.
