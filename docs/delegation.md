# Who will help William?

[Follow any of the 100 villages](https://zackharley.github.io/living-village/#society) · [600 trial results](../results/m61/delegation.csv) · [Event histories](../results/m61/all-encounters.csv) · [Earlier study](community.md)

## Two people agree to do the same job

In village 68 the player killed Thomas, a carpenter, at 10 am. Neither William nor John felt enough responsibility to move the body. In M60 Thomas stayed in the workshop for the entire week.

In M61, William went back at 14:16 and saw Thomas still lying there. John checked at 14:32 and asked William for help. William refused. At 14:34 William asked John. John refused too. Both fell below the rule’s threshold for empathy, loyalty and trust in the person asking.

John went to the market. At 15:24 Margaret agreed to help him. William was still looking. Alan refused at 15:29. Peter agreed at 16:15.

Margaret moved Thomas at 17:59 and reached the chapel four minutes later. At 18:07 Peter found the workshop empty. Matilda, a priest, finished the burial at 19:07. John and William each found help, but neither passed the news to the other. The two-minute exchange of refusals is also a limitation. A villager can ask someone who just asked them to do the same thing.

## Four unfinished tasks from M60

| Village | Earlier problem | What changed with visible blood |
|---|---|---|
| 34 | William had no willing co-witness | William checked at 14:04 and recruited Alan at the market at 14:25. Matilda finished the burial at 18:25. |
| 68 | Neither witness volunteered | Margaret collected Thomas. Peter arrived eight minutes after Margaret left. |
| 25 | No priest | William delivered Thomas at 12:48, returned at 19:02 and completed a lay burial at 20:32. |
| 75 | No priest | Matilda delivered Thomas at 11:30 and completed the burial herself at 19:11. |

Names repeat across villages. Numbers next to names in the data distinguish villagers. The two Matildas above live in different villages.

## What improved and what got worse?

We replayed the same 100 openings under both rule sets. Each edition ran 90 ordinary days and two seven-day murder trials, one with blood and one without. The player stayed still. M60 and M61 each had no deaths in the ordinary runs.

| Outcome per 100 killings | M60, blood | M61, blood | M60, no blood | M61, no blood |
|---|---:|---:|---:|---:|
| Thomas delivered to the chapel | 98 | 100 | 98 | 100 |
| Burials completed | 96 | 100 | 96 | 100 |
| Workshops producing boards | 98 | 100 | 98 | 100 |
| Additional deaths | 3 | 3 | 3 | 3 |
| Median minutes to first boards among reopened workshops | 2,708 | 2,709.5 | 1,859 | 2,550 |

Equal death counts hide different outcomes. With visible blood, villages 28, 64 and 90 had extra deaths in M60. In M61 the affected villages were 4, 28 and 96. These results do not establish why those deaths moved.

The median in the no-blood trials rose by 691 minutes. Comparing each of the 98 villages that reopened under both rules, 23 reopened later, 19 earlier and 56 at the same minute. The median change within a village was zero. Six were delayed at least twelve hours. The medians across groups can move sharply when some workshops miss a workday.

In the first design villagers sent helpers on old information. Of 177 accepted requests in the bloody trials, 175 helpers could no longer find the body. Requiring a fresh sighting reduced this to two of four. Two recruited helpers actually moved Thomas. That change has a cost. Witnesses made 226 trips to check the scene. Across those villages the engine logged 209 checks that found no body, including checks by people already present. Existing independent volunteers can still duplicate one another’s work. There is no village-wide notification. A useful next test would let people tell a witness who took responsibility and measure unnecessary travel, missed shifts and missed burials together.

## How a villager decides

* A direct witness who would decline the existing volunteer rule remembers the location for two days. After four hours the witness can check again. Hunger, fatigue, shock and immediate danger can delay that trip. A fresh sighting is valid for two hours.
* The witness seeks an awake person nearby, excluding the suspected killer, favouring officials and trusted people. A refusal delays another attempt by at least 30 minutes. Each candidate is asked at most once per witness and victim. A person already handling the same case can say so. Accepting the request does not give a helper the witness’s knowledge about the killer.
* A helper needs to be an adult, available, safe and sufficiently trusting. Unless the helper is a priest or reeve, empathy, loyalty and trust must total at least 125. The event records the first failed check. Those cutoffs are design choices.
* After a delivery the carrier can return six hours later. At the chapel the carrier checks for a completed or ongoing service. An available priest takes 60 minutes. A returning carrier can perform a 90-minute lay burial. No villager remotely checks whether the village has a priest. An interrupted service cannot complete for a different victim.
* This is the first use of delegation for the care of the dead. It does not generalize hiring, transport or food distribution. No funeral procession, recovery of a body from a dead carrier or negotiated division of labour is modelled.

## Reproduce

Run `cargo run --release --locked --example delegation -- 100 > /tmp/trials.csv` and compare with `results/m61/delegation.csv`. To export every M61 murder trace run `target/release/examples/delegation 100 --encounters > /tmp/murders.csv 2> /tmp/encounters.csv`. The build checks the 200 current murder replays and all six scenarios for seeds 25, 34, 44, 53, 68 and 75. The M60 baseline is compared with archived results. The initial discarded design is described above for context, outside the released replay set.

Minutes are elapsed from the 10 am opening. Zero in a time column means the event was absent. Requests count all victims. Removal, delivery, start of lay service and burial follow Thomas. Production measures the first new boards. Death counts include Thomas. The trace streams selected events before the bounded log rolls over. Use seed, case and event ID together. The parent column gives the first causal reference, which can point to an observation outside this export.

The bounded Delegation model checks local requests after a fresh sighting and at most one burial in an abstract single case. It does not prove eventual completion or Rust correctness. Rust tests cover refusal, replay, local knowledge, stale information and interrupted ceremonies.
