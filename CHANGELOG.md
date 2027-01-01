# The Living Village changelog

Each release includes a universal Mac build of Village Observer. GitHub also supplies the source at the tagged commit. [Browse releases](https://github.com/zackharley/living-village/releases).

## M112 — One village from the first morning

- Choose the village, board price and arrival time in Escape. The same economy runs from minute zero. F3 explains the last routine choice and competing options.
- Saves use a new slot. Keep M111 for older saves and staged scenarios.
- [Follow Peter’s missed turns and Hugh’s breakfast](https://zackharley.github.io/living-village/#continuity). Village 48 can lose everyone because nobody mills grain.

## M111 — Can a carpenter learn to bake? (M108–M111)

- Select **3 · Learn 60d** in the Escape menu and inspect John 44 with F3. The new Lessons villages combine paid teaching, rotating sellers, varied job search times and emergency meal breaks.
- Novices and teachers both occupy paid positions. A lesson requires two completed orders. Earlier openings keep their original rules.
- [Compare 270 replays and 100 starting villages](https://zackharley.github.io/living-village/#pathways). [Read the evidence and limitations](docs/pathways.md).

## M107 — Why Peter’s household went hungry

- [Follow the residents and closing businesses](https://zackharley.github.io/living-village/#inquest) across 60 replays. Inspect each resident’s market work and each closing tenant’s cash account.
- F3 identifies market jobs as lifetime totals. The study separates work before and during the replay.
- The economy runs under the same rules as M106. [Read the decisions and open questions](docs/inquest.md).

## M106 — Work and food after the joinery closes

- Town workers can use household stores, loans, relief and local requests for help. A job refusal leaves market work open to them.
- Press Escape and choose 53 · Start or 53 · +60d. F3 shows market jobs and household notes.
- [Follow Alan in 120 matched runs](https://zackharley.github.io/living-village/#support). Deaths fell from 23 to 14 and business closures rose from 43 to 63 across the 30 paired scenarios.

## M105 — Market Street changes hands (M91–M105)

- Follow the same property through vacancy, conversion and a new tenancy in Village 7. Choose Town openings with Escape. F3 shows accounts and work decisions.
- Businesses use data-defined recipes, property capacity, signed positions, daily plans and financial history. Workers can act on old information.
- [Compare 40 replays](https://zackharley.github.io/living-village/#town). The town is experimental. Displaced carpenters can lose access to food despite stocked markets.

## M90 — A workshop that can refuse a loss (M87–M90)

- Compare 7 · Firms and 7 · High board price. F3 shows the two businesses’ accounts and wood bids.
- Workshops and bakeries pay their own bills. Scarce timber goes to the higher qualifying bid. Businesses can pause, fail and reopen after funding.
- [Follow Village 7 and inspect 120 replays](https://zackharley.github.io/living-village/#firms). The one-coin board price leaves workshops idle. These scenarios are experimental.

## M86 — The village bakery (M80–M86)

- Choose 7 · Bakery or 7 · Bakery + scarcity. Read work notices with E at market and inspect accounts with F3.
- Bakers reserve ingredients and pay. Workers negotiate temporary wages, earn teaching fees and help hungry relatives. Carpenters can lose access to scarce wood.
- [Compare 320 replays and follow Hugh at the mill](https://zackharley.github.io/living-village/#orders). Earlier openings keep their original rules.

## M79 — Learning a second trade (M72–M79)

- Press Escape and choose 7 · Practice or 7 · Practice + scarcity. Try a shift near a bread-chain work point with E. Walking cancels practice.
- Residents can earn money outside their profession, learn from mistakes and work with experienced teachers. Existing scenarios retain their old rules.
- [Follow Hugh and Rose](https://zackharley.github.io/living-village/#skills) and compare 320 matched replays.

## M71 — Why did nobody bake?

- [Explore the famine](https://zackharley.github.io/living-village/#collapse) across ten villages and nine experiments. Compare the bakery stores, workforce and survival every five days.
- Follow Agnes from cutting wood to teaching a baker smithing. Check what John actually ate and how much time Hugh spent with his mentor.
- Research milestone. Gameplay and the experimental bread rules remain unchanged.

## M70.13 — Continuous player footsteps

- The player and camera follow confirmed positions smoothly when movement replies arrive in batches. Steps follow horizontal distance and ease into idle when you stop.
- Movement speeds, collisions and saves remain unchanged.

## M70.12 — Pixel interface and faster menus

- Pixel and Fine pixel draw square-edged controls and the palette at 1280 × 720 before scaling to your window. F4 retains the comparison modes.
- The village image stays still behind menus and journals. Offscreen villagers keep walking and making decisions while their joint animation waits until needed.
- Use F2 while walking to compare frame times. Larger windows should benefit most.

## M70.11.1 — Reconnect during play and respond to the first camera drag

- Read interrupted simulation replies in pieces and bound the wait for missing data. Distinguish a missing app helper from a dropped connection.
- Restart a disconnected simulation from the latest in-memory snapshot. Press R if a retry is needed. Recent movement or an unconfirmed action may be lost. Manual saves are separate.
- Process mouse drags before the interface and disable input accumulation during play. Pixel stays the default.

## M70.10 — A pixelated village

- [See the workshop](https://github.com/zackharley/living-village/blob/m70.10/docs/images/pixel-workshop.png). Pixel and Fine pixel use warm highlights, cooler shadows and a limited palette. Both use contact shadows and keep text sharp.
- Press F4 to compare Pixel, Fine pixel, Classic and Full quality in the same scene. Press F2 for live frame timing and draw calls. Use Fn if needed on Mac.
- The simulation, controls for movement and existing saves are unchanged.

## M70.9 — Faster Village Observer

- Performance mode starts automatically. F4 restores full resolution, multisample antialiasing and more distant shadows.
- Godot can skip unseen terrain and draw rigid character and workshop parts together. The new layout preserves all original terrain triangles.
- Movement updates reuse one background worker and request smaller replies. Opening J or F3 retrieves a full report. Village rules and saves are unchanged.
- [Benchmark and limitations](https://github.com/zackharley/living-village/blob/m70.9/PERFORMANCE.md)

## M70.8 — Bread and household earnings (M70.1–M70.8)

- Press Escape for 53 · Bread wages or 7 · Scarce fuel. F3 shows earnings and work decisions. Existing scenarios keep their original rules.
- Workers remember interruptions and earnings, weigh a local mentor’s account and consider food for dependents before training. Baker pay responds to practice, sales, stock and staffing.
- [Follow seven foresters](https://zackharley.github.io/living-village/#bread) and compare prices, payment timing and woodland renewal. Ordinary runs sustained all 490 residents for a month. Slow regrowth still led to collapse by day 60 in the ten original villages.
- [Study and limitations](https://github.com/zackharley/living-village/blob/m70.8/docs/bread.md) · [Downloadable evidence](https://github.com/zackharley/living-village/tree/m70.8/results/m70.8)

## M70 — The productive village (M64–M70)

Press Escape and choose 53 or 9 · New trades. Commission an extra plane for a nearby carpenter and ask about its use. Ordinary villages retain the M63 rules. The Observatory follows Matilda and compares 82 runs of work, apprenticeship, shared tools, timber scarcity and pottery. Both modes share a save slot. The universal Mac development build is ad hoc signed and unnotarized.

## M63 — Who pays when nobody buys boards?

Compare seven trade arrangements across three villages in the Observatory. Trace outside purchases, refused sales and local balances in headless replays. The Mac app keeps ordinary trade and the previous save slot. Universal development builds are ad hoc signed and unnotarized.

## M62 — Where did Matilda’s savings go?

Follow any of 582 carpenters through the opening months in the Observatory. Compare a year of bread affordability in ten villages with three distributions of starting wealth. The Mac Observer retains M61 gameplay and saves. The universal build is ad hoc signed and unnotarized.

## M61 — Who will help William?

Witnesses can ask nearby villagers to collect a body. People can decline or agree, and a later request can reach someone else. Carriers can return to check the chapel and conduct a burial if no service is underway.

Choose 34, 68, 25 or 75 from Escape. In village 68, two people volunteer independently. The Observatory compares 600 M60 and M61 runs and shows the encounters behind the decisions. F5 and F9 use a new M61 slot. The universal Mac build is ad hoc signed and unnotarized.

## M60 — Why did William leave?

This edition combines the M51 investigation and M52–M60 changes. Witnesses reconsider danger and warn familiar people. Villagers can remember bread requests, look for work earlier, take responsibility for the dead and ask an heir for permission outside the workshop. Removal, cleaning and burial now take separate actions. Compare 600 runs in the Observatory.

Choose Aftermath in village 44 or Living village 53 from Escape. Use E to speak, J for local news and F5/F9 for the separate M60 save slot. The Mac build is ad hoc signed and unnotarized.

## M50 — Can the village carry on without Thomas?

Play the Living village, Aftermath, Failed harvest or Matilda from Escape. Use E to interact, J for local news, F5 to save and F9 to restore. Compare 90 days in 100 villages, shocks and year-long traces in the Observatory.

## M49 — Will anyone share the cost of relief?

A failed harvest interrupts farming for a week. Villagers and the player can contribute loaves at market. The reeve spends finite dues and can import bread at a premium.

## M48 — What happens at a hearing?

At the Hall the reeve checks independent accounts and closes unsupported cases after a day. An order requires a later encounter with a solvent offender before coins move.

## M47 — Who is responsible for village funds?

A reeve collects one coin per week from solvent villagers met at the Hall. Service takes time. An eligible successor can fill a vacant office.

## M46 — Who reopens the workshop?

An heir receives personal stock, coins and the plane. A reported death can lead to local burial. Carpenters can join the new owner. Market shortages open six-hour apprenticeships.

## M45 — What keeps the bakery open?

Farmers supply grain. Millers turn grain into flour. Carts carry flour and fuel to the bakery. At market, E offers a paid delivery when supplies and capacity permit.

## M44 — Who may use the plane?

Ask the owner for six hours of permission. Employment also grants use. Taking the plane without permission can prompt a witness report. Ownership stays with the estate on return.

## M43 — Can William keep a promise?

Offer a tool or coin loan through E. A borrower needs to meet the lender to return it. Late repayment affects the next offer.

## M42 — Who depends on this household?

In Living village, E lets you ask about home. Heads and kin can leave food in a shared pantry. Dependants can draw on it while lodgers keep their own stores.

## M41 — Who might report me?

In Escape → Living village, nearby employers, friends and people seen filing at the Hall can deter theft. F3 shows the latest decision.

## M40 — Who spoke up for William?

Witnesses can warn housemates, withdraw help and report at the Hall. Employers can dismiss a worker they see strike someone. F3 shows recent accounts and filings. Compare the 100 pairs in the Observatory.

## M39 — Why did Thomas try to steal from William?

Compare nine versions of 100 villages. Press Escape in Godot to start a village 7 shortage and F3 to read food beliefs. All five information experiments give the same ten people six loaves each.

## M38 — What happens when someone resists?

Some desperate villagers threaten instead of stealing. A target can resist or surrender one loaf. A resisted demand can escalate to a blow.

## M37 — Would a hungry neighbour steal?

After a refusal and with no better local lead, weigh desperation against personal values, ties and witnesses. A mistaken belief can lead to a failed attempt.

## M36 — What happens after a day of severe hunger?

After a day at high hunger, NPCs lose ten health and gain fatigue. Damage repeats every twelve hours until fed. This is accelerated game time.

## M35 — What if a neighbour refuses?

Keep the goal until hunger subsides. Try a known local source and remember refusals for eight hours before asking again.

## M34 — Whose story does William trust?

Conversations pass on food leads. Trust limits credibility, old information expires and dishonest speakers can redirect suspicion.

## M33 — Who saw the bread?

Awake witnesses remember local purchases and meals in live play. Twelve leads per person decay with time.

## M32 — Where could William earn his dinner?

- Compare four mornings in 1,000 villages. Play village 44 before or after the killing from the pause menu. Fix duplicate scheduling during a fatal confrontation and keep checks for immediate danger when seeking alternative work. See docs/crisis.md for the paired test and limits.
- After Thomas died, William went a day without eating in 203 of 1,000 villages. Letting hungry villagers seek safe market work brought that number down to ten. Why did those ten still go hungry?
- [Compare all editions](https://zackharley.github.io/living-village/#needs)

## M31 — Who will share their last loaf?

- Let obligation, affection, loyalty, empathy and personal need shape local requests and refusals. Preserve stronger commitments when relationship memory fills. Risk tolerance changes how early people buy reserves. Share.tla and Ties.tla model consent, conservation and bounded retention.
- In 200 villages, 126 people made 594 requests for bread. Only four requests ended in a gift. Trust helps someone decide whom to ask. The neighbour also needs bread to spare and a reason to give it up.
- [Compare all editions](https://zackharley.github.io/living-village/#needs)

## M30 — Does buying bread early help everyone?

- Plan for the next meal using private inventory, hunger and a six-hour price memory. Save towards the expected cost or pack one spare loaf. Recheck the actual price on arrival and keep enough cash for another loaf. Reserve.tla checks a bounded purchase.
- Agnes in village 53 cut her longest meal gap from 26 hours and 30 minutes to 15 hours and 55 minutes. Across the villages, time at high hunger fell by 91%, but failed meal attempts rose from 1,469 to 3,453. An empty stall accounted for 3,215 of those failures.
- [Compare all editions](https://zackharley.github.io/living-village/#needs)

## M29 — What can William do when the bench is busy?

- Reconsider work after three failures. Check shared openings on arrival, pay at most one applicant per six-hour window and remember unsuccessful bids. Retry.tla covers the bounded change of plan. The existing market model covers competing claims.
- After three delays a worker can ask about a market shift or take a break. The time labelled waiting fell by 59% across all 200 villages. A break also ends a waiting streak, so this alone cannot tell us whether people earned more.
- [Compare all editions](https://zackharley.github.io/living-village/#needs)

## M28 — When should hunger interrupt work?

- Prioritize immediate danger, urgent food and exhaustion before routine tasks. Sleep restores energy and ends by dawn when close. Stress recovery counts elapsed 40-minute boundaries. F3 explains the last decision. Priority.tla checks abstract preemption. The 200-village study measures the combined changes.
- In M27, 229 villagers went two days without food. After we changed how villagers respond to urgent hunger and recover from stress, none did. Yet 1,188 people still ran into at least 20 consecutive work delays. What else could they do while the bench is occupied?
- [Compare all editions](https://zackharley.github.io/living-village/#needs)

## M27 — Thirty days in 200 villages

- Audit 9,800 neighbours using the same simulation as the Mac app. Compare the older rules, inspect individual turns and replay an outlier by village and actor.
- Check the effect of one bread purchase across 200 villages. Read the findings in the [Observatory](https://zackharley.github.io/living-village/#routines).
- This milestone measures behaviour. Gameplay rules remain unchanged.

## M26 — The consequences of a purchase

- See what changed after an action. Press J for your last 12 actions, including gifts and purchases.
- Press F3 to compare what happened with a replay that skips your action. A separate forecast shows what would happen if you stayed in place for a day.
- Press Escape to start over in village 7 or village 48. Try buying bread in both. Read about Margaret’s breakfast in the Observatory.

## M25 — Living routines

- Watch workers fetch supplies, stop for breaks and prepare for work. Meals and visits take time too.
- See villagers use their hands while working, eating and carrying supplies. Preparation can be interrupted before work pays out.
- Check the opening hour in the Observatory. Earlier headless studies retain their original timing.

## M24 — Walk the village

- Move with WASD and hold Shift to run. NPCs follow measured roads. The game clock stays at 12×.
- Use E within reach. Escape pauses. F3 opens a read-only inspector. Experimental controls remain available in headless tools.

## M23 — A clock for live play

- The day now passes at 12× by default. Choose 1×, 12×, 60× or 120× with keys **1–4**. Press **Space** to pause.
- Live play sends time, travel and interaction requests to Rust in the background. The clock shows seconds and preserves them through speed changes, saves and rewind.
- [Compare four walks to market](https://zackharley.github.io/living-village/#clock). All four reached the stall at the same village time.

## M22 — Within reach

- Click a villager to approach and give one coin. Press **E** for nearby actions, including opening the workshop door and buying bread at market.
- Carry, drop and return the carpenter’s plane when it is available. Taking it leaves ownership unchanged.
- Check the [recorded workshop visit](https://zackharley.github.io/living-village/#reach) to see how a closed door prevented a gift. Actions take one village minute and can fail if circumstances change.

## M21 — Walk to market

- Start as the traveller in a blue coat and gold hood. Press **W** to leave the workshop for the market. Villagers continue their routines during the trip.
- Choose another destination with **A / D**, or click a visible destination. Drag to orbit, scroll to zoom and press **Space** to pause.
- Open Observer with **F3** at a stop to check the same village. This version follows roads between sites. Free steering and conversations remain future work.

## M20 — Behaviour checks

- Follow Hugh’s three failed attempts to buy bread and Edith’s wait for the carpenter’s plane in [Behaviour](https://zackharley.github.io/living-village/#audit).
- Automated checks examine 400 week-long runs on GitHub. Review examples are bundled with the Observatory. The Mac sandbox retains the M19 controls.

## M19 — Investigate a village decision

- Compare 100 villages and see the first time each bystander’s routine changed.
- Replay decisions with different bread supplies, tools or job openings. The Observatory identifies cases those tests cannot explain.
- Open [Investigate](https://zackharley.github.io/living-village/#investigate) to follow Peter, Edith or Thomas. The investigation runs in the browser. The Mac app provides the live simulation sandbox.
- Village Observer 0.7.0 includes the current simulation and updated workshop Chronicle.

## M18.5 — Village Observatory

- Read the market and workshop stories, inspect individual actions and compare paired experiments in the browser.
- Published the Observatory and Chronicle on GitHub Pages with automated freshness checks.
- This milestone focused on the website. The included Mac download is the unchanged M18 sandbox.

## M18 — A shared market

- Smiths and carpenters compete for tools and paid work.
- Trusted villagers can advance a coin for tools and receive repayment from wages.
- Compare four market scenarios in Observer.

## M17 — A missing plane

- Carpenters can search, ask for leads, borrow equipment, buy replacement kits or find other work.
- Step through decisions and replay three missing-tool scenarios.

## M16 — The carpenter’s plane

- Track one physical tool through use, travel, interruption and inheritance.
- Inspect ownership, custody and production in Observer.

## M15 — Routes and the workshop

- Combined M14 and M15 release. Villagers travel along shared routes and use different parts of the workshop.
- Close the partition to compare what villagers see and hear.

## M13 — Village Observer

- First live Godot sandbox with a local Rust simulation, villager inspection, interventions, snapshots and rewind.
- Includes the earlier M12 work on danger and interruptions.
