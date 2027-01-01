# M0 review and decision record
ADR 1 • A single writer owns a serializable world. Start from a seeded population with empty evidence and a sorted calendar. Integer minutes and stable insertion tickets order attempts. A step removes the earliest entry, advances time and checks preconditions against the latest committed state. Reject stale attempts without partial effects. Immediate input follows due work at the current boundary. Travel costs time. A realized event records changes and earlier causes. Observation creates personal evidence only through local perception or testimony. Choice sees self and perceived context. Independent integer draws use seed, time, person and purpose. No wall clock enters a transition.

ADR 2 • Stable dense IDs with permanent tombstones avoid reuse. Prefer a vector of records, indexed occupancy and sparse directed ties to an ECS or global scans for interactions. Split hot data or parallelize only after profiling. JSON via serde favors auditable replay over compact binary storage. Bound recent traces even though that limits historical interrogation. Archive snapshots externally when long histories matter.

ADR 3 • Reproducibility conflicts with absolute resistance to metagaming. Test sensitivity and leakage, never promise secrecy against developer access. The 512 byte goal excludes variable social and historical data. A million people, lifetime causality and high fidelity everywhere need separate experiments. Keep a single level of detail for now. Open questions include medieval jurisdiction, currency sources, estate timing, how to score narrative surprise and whether player presence during prehistory changes the experiment. Use illustrative rules pending evidence.

## Verification boundary
S is the serialized state, S0 the generator output, A checked commands and scheduled attempts, T one atomic resolution. Models project separate slices. Time uses three distinct deadlines with arbitrary cancellation. ActionResolution handles two ordered competitors. Identity allocates three slots. Location walks four edges. WorldKernel appends four outcomes. Mortality races a single attempt. Ownership explores sale, theft and rejection. Inheritance races two heirs. Knowledge abstracts a witness and listener with two hidden alternatives. Weak fairness of Advance assumes the scheduler runs and finite input. Progress means eventual completion of each finite example. No composition proof or universal information flow guarantee follows.

Compare generated calendar traces with a sorted list oracle, project small transactions onto model states, vary hidden inputs while fixing perceived evidence, assert world invariants and compare replay bytes. Keep full TLC logs for failures. Proptest explores executable traces. Criterion measures loads separately from correctness. Loom waits for concurrency, Miri for unsafe code, Kani for small isolated arithmetic contracts, Apalache for larger symbolic bounds and TLAPS for inductive proof obligations.

## Executable conventions
* IDs index people permanently. Player 0 stays idle during history. Thomas 1 employs William 2. Family is inferred from residence. The first fifteen sites are public, the remaining sites are homes. Every road connects to the market. Travel reserves a destination and blocks interaction until arrival. Occupancy retains the origin for indexing.
* Traits in order are honesty, courage, empathy, aggression, curiosity, loyalty, ambition, greed, risk tolerance, sociability and faith. Emotions are fear, anger, grief, happiness, stress and guilt. Scores correspond to sleep, eat, work, visit, report and seek. Maximum wins, later index wins ties. A plan has at most a trip and an attempt. The current score vector and plan persist on each person.
* A shift produces 14 bread or two units of the occupation's good. Merchants take one unit plus overflow for one coin each. Two coins fund wages, with one withheld for outstanding debt and one paid to a living employer where applicable. The first living housemate by ID receives title and cash upon NPC discovery. The demonstration abstracts courts, outside demand and competing claims.
* A belief stores victim and optional suspect, acquisition mechanism, time, immediate source, confidence, significance and event reference. Events keep recorded parent IDs. Knowledge can outlive retained trace detail. No link implies counterfactual necessity. History caps are 2048 events, 2048 reports, 16 memories and 24 ties per person. Major decisions and observations are logged. Ordinary actions overwrite current state. Commands, world fields and debug interventions are trusted developer APIs. Use player() as the gameplay boundary.
* Event, report and actor IDs are local to a timeline. A report tuple is reporter, victim, optional suspect and event. The snapshot serializes fields directly from src/lib.rs. There is no version migration. Cases stage the player and Thomas at the workshop, displace other occupants to market and optionally add William. This changes presence and can interrupt travel. Compare witness with alone as a combined change of presence and perception.

ADR 4 • The chronicle renders existing records offline without changing transitions. The browser receives a projection of the names, places, totals and retained events. The inspector snapshot is read-only. Highlights show first instances of repeated news by mechanism and suspect, first filings by suspect, William's recorded decisions and major changes. Every entry removes this selection. Follow includes the actor, target, victim and named suspect, so it cannot serve as a private player journal. Entries trace recorded parents only. Future work should replace the English knowledge event parser with typed payloads before changing event wording.

## ADR 5 • Interruptions and perceived danger
M12 keeps minute timestamps. A direct event cancels a present witness's scheduled turn, marks the previous activity interrupted, and enqueues reconsideration at the same timestamp with a fresh ticket. This allows simultaneous interventions such as departure or intimidation before the response. The response is immediate in model time. No sub-minute reaction time is sampled. Arrivals perceive their destination before committing an action. Calls for help exchange local testimony. A quick freeze or call may lead to shelter or a period of recovery.

The sparse situations map stores the last response, a short-lived threat, shock deadline and up to 16 place memories. Work eligibility is separate from its score. Selection and execution both check it. Local checks include a visible obstruction and recent recognition of a perceived attacker. No remote position lookup enters planning. A workplace association can inhibit planning from elsewhere. Clearing the body leaves that association intact. The model allows a priest to resume duties around an unbloodied body after distress fades. A threat also reduces the appeal of reporting for up to a day, scaled by risk tolerance. Scores describe a heuristic and have no clinical interpretation.

The physical scene includes the site, a body, visible blood for lethal attacks, concealment, discovery time and clearance. One day after discovery, a local visit with an existing report can trigger abstract cleanup. This omits transportation and staffing. The inspector shows active scenes and current work rejection reasons. Historical decisions record blocked work separately so the chronicle skips it when ranking viable alternatives. Reaction scores in order represent flight, freezing, calling for help and immediate reporting. The emergency replaces the six routine candidates while acute. Other activities have no general environment constraint language.

Situation.tla projects a single perception, interruption, choice, cleanup and recovery. It checks that unseen hazards alone leave work available, recognised danger preempts it, and clearing a hazard preserves shock until recovery. Weak fairness assumes those phases progress. It abstracts the Rust timing, scores, role exemptions, multiple people and asynchronous travel. The bounded model and Rust regression tests establish separate claims.

Open questions include response timing after reaching safety, bystander credibility, authority response, help that travels beyond a room, and calibration of recovery periods. Older snapshots lack new state. Keep them with the matching executable.

## Seed 7 visual replay

The [Godot slice](visual.md) consumes a bounded read-only export. There are 76 samples and no changes to simulation transitions. The film integration test compares the entire bundled fixture to the CLI and checks the workshop, home and hall milestones. The ten finite TLC models cover existing simulation contracts. Camera paths, animation and macOS launch behavior are outside those checks.

## M13 observer session

Godot owns the camera and renders interpolated road positions using remaining calendar times. A single Rust helper owns the world over private standard I/O. Each request starts with the selected ID and a command. Each reply is JSON prefixed by its four-byte little-endian length. Observer reads private records for display only. The simulation still reasons locally. Only an explicit developer shock removes market bread, with a nonzero stock guard and a recorded loss. Injury applies damage immediately without the player console’s two-hour wait. Resolving events due at the same minute before responding makes immediate reactions visible when paused.

Six manual snapshots and twelve recent checkpoints bound retained copies. The Rust test compares the state hash after 61 minutes with the headless witness scenario and checks rejection, rollback and capacity. The Godot exercise checks picking, intervention, inspection, playback, rewind, seed changes and restore. A local stress check ran nine setups across seeds 7, 28 and 9021, removed bread and advanced three 30-day steps before restoring each snapshot. All 27 restored the initial clock. The existing ten TLC checks cover simulation contracts. They do not model the new UI, developer shock or transport.

## M14–M15 • Workshop

The [workshop study](workshop.md) documents the shared map, timing and paired results. A stockroom journey reserves its route until arrival. Live door changes are rejected while reserved. Seed 4 exposed a distinct initialisation case with a journey already in progress. Staging a shut door extends inbound stockroom arrivals without changing ticket priority. Closed doors and anonymous noise survive snapshot round trips.

Workshop.tla checks an eight-state abstraction of an incident followed by an exit, including the prohibition on identifying by sight through a shut door. It assumes a journey and does not verify intersections or NPC decisions. Executable tests check 5,800 directed workshop routes, evidence isolation, range, later discovery, save/restore and the seed 4 setup. The Godot exercise checks route display, switching the partition and rewinding. Open questions include whether people can open doors themselves and how attention should vary while travelling.

## M16 • Physical custody

The enum for the single carpenter’s plane makes custody mutually exclusive. The holder travels with the tool. Dropping records a site and fixed station independent of later movement. Death and interruption release custody before reactions. The existing estate transition assigns title once. A bounded 16-entry tool log retains the event ID for a causal drop or settlement when available. Busy shifts and unavailable tools cause lost work. The [paired experiment](plane.md) quantifies this constraint.

Plane.tla checks an abstraction with two people and one tool, covering single custody, death release, blocked discovery and eventual settlement when an heir exists. It does not model actual geometry, finances or animation. Rust tests separately cover those custody transitions, reach, wages, travel and save round trips. Competition during warmup changed seed 4’s arrival pattern. The inbound route regression now schedules the traveler explicitly before shutting the partition.

## M17 • Recovering a blocked shift

A failed shift can schedule a ten-minute search. Seeing a busy bench suppresses the search. A carpenter can spend eight more minutes asking a nearby trusted person. Sightings are private, direct and useful for four hours. A remembered location guides travel. Taking possession still requires a local check on arrival. A failed lead can send the carpenter to market. A loan requires a willing nearby holder and preserves title. A kit reserves the same bench as a normal shift. Urgent reactions can interrupt a plan.

World snapshots include the pending phase, lead, sightings, options, counters and last twelve plan entries per participating carpenter. Observer advances the existing event queue to the selected person's due time. Recovery.tla checks termination and possession safety in a finite abstraction with a disappearing object and two checks. Rust tests cover real travel, stale testimony, consent, emergency interruption, kit costs and replay. See the [paired results](planning.md).

## M18 • Shared market and wage advances

Smiths wear out a hammer in 24 successful shifts. They use personal spare tools first. With none left, a failed shift can send them to market. Smiths and carpenters share market scoring, actual stock, treasury and the existing event queue. Smiths value durable replacement equipment more highly. A market job pays immediately and can be claimed once per fixed six-hour window. Calendar tickets break ties. Work and purchases are checked again at the time of resolution.

A borrower exactly one coin short can ask an awake local NPC with at least five coins. Borrower trust must reach 50 and lender trust 60. The first eligible lender in local occupancy order can fund the purchase. Funding and sale happen in one turn. Each borrower can have one open advance. Payroll transfers the next available coin after existing deductions, including from day work. Settlement increases lender trust by three and records the original event ID. Death of either participant cancels the claim without moving funds. Automatic payroll is an accounting convention. It abstracts travel, enforcement and inheritance of debt.

Market.tla checks two applicants, one financed kit and one job in either order. Eventual repayment assumes an enabled settlement and fair progress. The model excludes shortages of wages, death, restocking and travel. Rust tests cover those boundaries including equal-time ordering, zero net wages, refusal, replay, mortality, coin balances and the trip from an actual failed forge shift. The [study](market.md) uses staged queues to isolate trust and scarcity.

## M18.5 • Observatory

The [reading room](../observatory/README.md) compares scheduled turns and hourly observations without changing simulation rules. Raw action logs are generated into target and embedded in the offline site. Counts match the original M18 paired CSV. Seed 6 exhibits a missed meal after shared bread runs out. The reserve intervention affects both price and availability. Separating those effects remains open.

## M19 • Investigating individual decisions

The [investigation](investigation.md) replays isolated turns from cloned worlds. Observations stay outside the game state. Each replay verifies the unmodified turn against the original. A bounded 30-day log for one pair at a time produces one record per bystander. No change to the scheduler, actor knowledge, wages or production rules was required.

## M20 • Behaviour checks

The [audit](audit.md) reads scheduled turns outside the engine, even when the narrative log omits a routine action. Suspicious streaks are review material. Impossible outcomes fail verification. Each actor retains at most three observations per detector.

## M21 • One player on the shared roads

The existing player occupies person 0. Walk starts a Rust journey using the same travel and path calculations as NPCs. The session holds one arrival deadline because the player has no autonomous calendar ticket. A tick stops at that deadline, after processing all NPC turns due then. Placement restores local presence. Only view and tick are accepted in transit. A checkpoint before departure allows rewind after arrival. The inspector is still a trusted local tool with full state. The player HUD uses locations, travel times and nearby names, never private reasoning.

Walk.tla abstracts one journey of one to three ticks. It checks location exclusion in transit, arrival time and eventual completion under fair ticks. It does not model paused time, geometry, NPC schedules or rendering. Rust tests exercise all 870 directed journeys for village 7 and compare three live trips with reference world hashes. Godot tests exercise walking, pausing, camera tracking, mode switching and rewind.

## M22 • Local actions

The [player controls](observer.md) send actor 0 and a concrete target through the observer pipe. Rust validates the target, advances one minute and rechecks the offer before applying existing transitions. An invalid starting request takes no time. If a person leaves or a price changes during approach, the minute passes without a transfer. A reserved workshop passage can also prevent a door change. Undo restores the checkpoint from before the attempt. Picking up a plane changes custody only. There is no simulated permission or theft response for tools yet.

Godot pauses while the menu is open and animates a short approach and return around the Rust transition. Locality still uses the site, stationary presence and workshop sight lines. The animation has no independent collision model. The HUD shows only local offers and the player's own purse and bread. The trusted developer client still receives full state.

Reach.tla checks a bounded choice between payment and pickup when availability can change. It abstracts the guards and does not prove that the executable implements them. Rust regression tests cover lost contact, a closed partition, price mismatch and tool custody. The Godot test covers selection, animation, gifts, latch, pickup, drop, return, buying bread and undo.

## M23 • Two clocks in live play

Godot accrues delivered frame time in fixed 1/60 real-second steps. At 12× each step earns 12 units of 1/60 village second. Sub-step residue stays on the client. Rust owns the committed phase within the minute, the travel countdown and every scheduled decision. Only whole minutes go to the NPC calendar. A pulse that crosses arrival is split there. NPC turns due at the boundary resolve before the player becomes local. Remaining time runs with the player present. Legacy minute ticks still stop at arrival. The session saves and rewinds committed phase alongside world snapshots.

Live travel, local interactions and time updates use a single pipe worker at a time. The main thread collects completed snapshots, interpolates movement and draws the scene. It batches time about four times per real second, also sending at minute and arrival boundaries. A single queued action follows outstanding time. No backlog of per-frame messages accumulates. The UI may briefly show a pending journey while waiting for confirmation. Nearby pauses the clock. A local action still costs exactly one village minute, separate from playback speed.

Initial load, switching to Observer, developer commands and shutdown can still block. F3 drains outstanding time before handing the same session to the inspector. This is a simulation clock, not elapsed time while the game is suspended. Engine frame caps or prolonged stalls can slow play. There is no independent physics world or free steering yet.

Pulse.tla checks conservation and fair delivery for eight units with at most one batch in flight. It assumes successful delivery. Rust tests compare world hashes through irregular batches, including overshoot, and check the last unit before arrival and sub-minute saves. Godot smoke tests use synthetic frame deltas, pause, rate changes, an in-flight command, F3 and save/restore. These are not physical Mac frame-rate measurements.

## M24 • Physical sessions

The field protocol uses a 12× calendar and 60 fixed physical inputs per real second. Rust steps the body against metre footprints baked by tools/roads.py and the workshop walls, bench, partition and map edge. Walking follows camera-relative input with sliding. NPCs follow the baked road graph at 1.4 m/s. They wait at the endpoint until the next whole calendar minute. Actors may overlap one another. Small decorative features and camera occlusion remain approximate. Nearest-site labels are approximate outdoors. Local actions additionally check physical reach. The renderer receives authoritative positions over a single ordered worker.

The first 180 days use the historical model. At handoff, journeys still underway restart from their origin on physical roads. Field mode uses the same rules in game and headless. The M23 and earlier scenario protocols preserve their original travel costs. Stride.tla checks a bounded corridor with a fixed gate. Rust tests cover chunking, speed and partition collision. No claim of collision-free crowd simulation.

## M25 • A working day

Physical sessions use elapsed ten-minute units for needs. Preparation (2–5 village minutes) shares the existing calendar ticket. Threats can cancel it and the work transition rechecks equipment. A meal takes 8–18 minutes and a successful shift lasts 50–85 minutes followed by a short break under normal conditions. Work still settles once at shift start. The supply trips outside the market and workshop are local movement within a shift. Bundles illustrate that work and have no independent inventory. Task.tla checks cancellation and payment in an abstract single task. Rust tests exercise threats and missing equipment.

Control and free sessions run the final day of warmup with these rules. Other scenarios shorten inherited timers on entry. Comparisons across releases therefore involve different starting states. The historical experiments retain their original timing.

## M26 • Comparing decisions

For a valid attempt, advance a copy through the same one-minute wait as the checked transition. Compare the resulting balances, custody or latch with the real outcome. Only completed changes enter the 12-entry session journal. Gift replies use templates selected from recipient state. They add no beliefs or decisions.

One continuing copy follows the same movement inputs without the last action. It stops just before another action settles or after one day. Separately, two disposable copies advance one day with no movement. Both comparisons count distinct NPCs whose activity, site, destination, hunger or health differs at a minute boundary and retain the first example. Direct balances and trust are reported separately. Minute checks can miss shorter differences and do not compare every memory or pose. This is observation only. Neither replay changes the world or informs NPC decisions.

## M27 • Behaviour review

Godot and the offline routine audit share the playable constructor. The audit steps the calendar directly with a stationary player. It records counters per person, streams single-person replays on demand and publishes up to 24 selected turns per triggered screen with omitted counts. See [the review](routines.md). The historical simulation remains available for comparison. No change to NPC choices or critical contracts.

## M28 • When should hunger interrupt work?

Prioritize immediate danger, urgent food and exhaustion before routine tasks. Sleep restores energy and ends by dawn when close. Stress recovery counts elapsed 40-minute boundaries. F3 explains the last decision. Priority.tla checks abstract preemption. The 200-village study measures the combined changes.

## M29 • What can William do when the bench is busy?

Reconsider work after three failures. Check shared openings on arrival, pay at most one applicant per six-hour window and remember unsuccessful bids. Retry.tla covers the bounded change of plan. The existing market model covers competing claims.

## M30 • Does buying bread early help everyone?

Plan for the next meal using private inventory, hunger and a six-hour price memory. Save towards the expected cost or pack one spare loaf. Recheck the actual price on arrival and keep enough cash for another loaf. Reserve.tla checks a bounded purchase.

## M31 • Who will share their last loaf?

Let obligation, affection, loyalty, empathy and personal need shape local requests and refusals. Preserve stronger commitments when relationship memory fills. Risk tolerance changes how early people buy reserves. Share.tla and Ties.tla model consent, conservation and bounded retention.

## M32 • Where could William earn his dinner?

Compare four mornings in 1,000 villages. Play village 44 before or after the killing from the pause menu. Fix duplicate scheduling during a fatal confrontation and keep checks for immediate danger when seeking alternative work. See docs/crisis.md for the paired test and limits.

## M33 — Who saw the bread?

Awake witnesses remember local purchases and meals in live play. Twelve leads per person decay with time.

## M34 — Whose story does William trust?

Conversations pass on food leads. Trust limits credibility, old information expires and dishonest speakers can redirect suspicion.

## M35 — What if a neighbour refuses?

Keep the goal until hunger subsides. Try a known local source and remember refusals for eight hours before asking again.

## M36 — What happens after a day of severe hunger?

After a day at high hunger, NPCs lose ten health and gain fatigue. Damage repeats every twelve hours until fed. This is accelerated game time.

## M37 — Would a hungry neighbour steal?

After a refusal and with no better local lead, weigh desperation against personal values, ties and witnesses. A mistaken belief can lead to a failed attempt.

## M38 — What happens when someone resists?

Some desperate villagers threaten instead of stealing. A target can resist or surrender one loaf. A resisted demand can escalate to a blow.

## M39 — Why did Thomas try to steal from William?

Compare nine versions of 100 villages. Press Escape in Godot to start a village 7 shortage and F3 to read food beliefs. All five information experiments give the same ten people six loaves each.

## M40 — Who spoke up for William?

Witnesses can warn housemates, withdraw help and report at the Hall. Employers can dismiss a worker they see strike someone. F3 shows recent accounts and filings. Compare the 100 pairs in the Observatory.

## M41 — Who might report me?

In Escape → Living village, nearby employers, friends and people seen filing at the Hall can deter theft. F3 shows the latest decision.

## M42 — Who depends on this household?

In Living village, E lets you ask about home. Heads and kin can leave food in a shared pantry. Dependants can draw on it while lodgers keep their own stores.

## M43 — Can William keep a promise?

Offer a tool or coin loan through E. A borrower needs to meet the lender to return it. Late repayment affects the next offer.

## M44 — Who may use the plane?

Ask the owner for six hours of permission. Employment also grants use. Taking the plane without permission can prompt a witness report. Ownership stays with the estate on return.

## M45 — What keeps the bakery open?

Farmers supply grain. Millers turn grain into flour. Carts carry flour and fuel to the bakery. At market, E offers a paid delivery when supplies and capacity permit.

## M46 — Who reopens the workshop?

An heir receives personal stock, coins and the plane. A reported death can lead to local burial. Carpenters can join the new owner. Market shortages open six-hour apprenticeships.

## M47 — Who is responsible for village funds?

A reeve collects one coin per week from solvent villagers met at the Hall. Service takes time. An eligible successor can fill a vacant office.

## M48 — What happens at a hearing?

At the Hall the reeve checks independent accounts and closes unsupported cases after a day. An order requires a later encounter with a solvent offender before coins move.

## M49 — Will anyone share the cost of relief?

A failed harvest interrupts farming for a week. Villagers and the player can contribute loaves at market. The reeve spends finite dues and can import bread at a premium.

## M50 — Can the village carry on without Thomas?

Play the Living village, Aftermath, Failed harvest or Matilda from Escape. Use E to interact, J for local news, F5 to save and F9 to restore. Compare 90 days in 100 villages, shocks and year-long traces in the Observatory.

## M51–M60 · [William, Matilda and the workshop](community.md)

| Stage | Rule or evidence |
|---|---|
| M51 | Reproduce the M50 delay, missing meal income and blood comparison in paired trials. |
| M52 | Reassess during shock at ten-minute intervals or one minute after a local arrival. Keep one calendar entry per actor. |
| M53 | Warn a familiar local person once per incident and reconsider shelter when trust or danger warrants it. |
| M54 | Select one household head using age and resources. Link kin and dependents to that head. |
| M55 | Remember one declined bread request for two days. A willing witness can make a separate trip to collect a body. |
| M56 | Let hunger increase willingness to enter employment. Seek market wages earlier when broke. |
| M57 | Require a local adult carpenter with funds and a vacancy to hire. Ask for short tool permits elsewhere. |
| M58 | Separate removal, delivery, burial, cleaning and recovery after food and rest. |
| M59 | Settle the estate once on removal. Rank household claims by kinship, adulthood, trade and trust. |
| M60 | Compare 100 seeds across three situations and two rule sets. Test saves during removal and show both editions in the Observatory. |

## M61 · Local delegation

[Study and limitations](delegation.md). Each direct witness who would otherwise decline a collection can remember one appeal per victim. The witness can ask a given person once. Contact requires local sight. The request carries an observed location and event reference. Accepting gives the helper a duty, without adding the witness’s beliefs about guilt. Each officiant reserves one named case. Interruption invalidates completion. A carrier’s appointment prompts a local check, preserving uncertainty until the chapel visit. All new lists are bounded by the finite population and incidents, and travel uses the existing calendar ticket.

## M62 · Offline economic observation

The opening ledger observes scheduled turns externally and keeps a fixed account per person. Single-attempt probes and wallet reallocations exist only in disposable experimental worlds. No new NPC knowledge, persistent fields or gameplay changes. [Scope and checks](earnings.md).

## M63 · Trade boundary

External buyers acquire only accepted production. Rejected units stay in the market above its soft storage target. Suppliers can fill a treasury order up to a stock target. Both sides settle atomically against separate quantity limits per good and period. Boundary.tla checks a small finite example with two production attempts, one export slot and two possible imports. It omits clocks, internal transfers and save files. Ordinary worlds omit the optional state.

## M64–M70 · Productive village

Use an optional, serialized production state and the existing scheduled work transition. Reserve a particular plane until the user releases it. Require inputs before equipment use, pay only for successful production, charge for manufacture and repair, and record experience against the practiced trade. Decisions use personal setbacks and local encounters. WorkshopCapital.tla projects two authorized users competing for one tool with finite wear, timber and repair. It omits wages, regeneration, learning, social decisions and time. M63 remains a separate control.

## M87–M90 · Enterprise accounts

[Business rules and evidence](firms.md). Enterprise.tla models outstanding claims and spending from one finite account. The executable checks both businesses alongside public and personal cash and physical goods. M86 remains a separate control.

## M91–M105 · Markets, evidence and tenancy

[Town contracts](town.md). The optional Town uses dated evidence for intentions and checks authoritative state at execution. Tenancy.tla covers one property and two positions. Keep historical controls separate.

## M106 · Town and household turns

[Integration study](support.md). Settle work once, run common social and survival actions with the town attached for sales, then select a single economic planner. Keep market work independent from job refusals. Historical scenarios retain their original order.

## M107 · Review of economic outcomes

[Inquest and decisions](inquest.md). Investigate deaths, abrupt closures and repeated exclusion by default. Record the actual sequence, the local options, the accounting, matched controls and what remains unknown. Classify intended consequences, deliberate simplifications, suspected artifacts and demonstrated defects separately. Document why a shortcut is acceptable and when to revisit it. A target survival rate cannot substitute for a believable mechanism.

## M108–M111 · Market access and paid instruction

[Matched study](pathways.md). Historical towns keep their original settlement order. The Lessons experiment rotates stocked sellers, keeps two batches of starting capital plus one bill, varies retry delays, allows an immediate paid meal and links one teacher ticket to a paid novice ticket. Apply the learning bonus only after both people complete work. No vacancy or skill information from these audits is passed into travel decisions.

## M112

The playable world starts at minute zero with integrated institutions. Joining changes control only. Historical inputs are isolated from live starts and saves. See [the continuity study](continuity.md).
