# Village Observer • M111

Press Escape and use the bottom row. **3 · Lessons** and **53 · Lessons** open villages with funded teaching, staggered job searches, rotating sellers and emergency meals. Both pay six coins per board. Choose **3 · Learn 60d** and inspect John 44 with F3 to see the lessons from Rose 22. **53 · Learn 60d** shows the same rules in a village with thirteen carpenters. The other Town openings retain M106 rules. [Compare the runs](pathways.md).

F3 labels market jobs as lifetime totals. Use the [M107 inquest](inquest.md) for jobs since the start of the experiment.

Press Escape and choose **53 · Start** or **53 · +60d** for the integrated town. F3 includes market jobs and household notes. [Follow Alan](support.md).

Press Escape to compare **Town · Start**, **+2d**, **+4d**, **+8d** and **+60d** in Village 7. Each opens a new simulation at the selected elapsed day. **Bid 6 · +8d** changes the price paid for boards. F3 shows property accounts and personal decision evidence. [Historical M105 comparison](town.md).

Press Escape and compare **7 · Firms** with **7 · High board price**. Both replace five wood per day. The merchant pays one coin per exported board in the first and six in the second. F3 shows managers, business status, wood bids and accounts. [Read the comparison](firms.md).

Choose **7 · Bakery** or **7 · Bakery + scarcity** to play with a separate bakery till. Press E at market to read work notices. A vacancy can disappear on your way there. At a work point use E to try a shift. F3 shows bakery receipts, ingredient purchases and pay alongside village-wide temporary contracts, teaching and family transfers. [Experiment and limits](orders.md).

Choose **7 · Practice** or **7 · Practice + scarcity** under Escape. Near the bakery, field, mill or woodland work point press E to try a shift. Stay there until the countdown finishes. Walking cancels without consuming inputs. Solo work can take 75 village minutes (6 minutes 15 seconds at 12×). F3 shows the most recent work note. [How workers learn](skills.md).

M71 adds a [study of the famine](collapse.md). Choose **7 · Scarce fuel** for the starting conditions. The controlled replays use an idle player. Player actions can change the outcome.

**If the simulation disconnects**, the app tries to reconnect automatically. It keeps the latest complete snapshot in memory after full replies and about every ten seconds of movement updates. You may lose recent movement or an action whose reply never arrived. Check the journal before repeating a purchase. If the connection drops again within 30 seconds, press R to retry or Escape to choose another village. Keep using F5 for manual saves. Closing the app discards the reconnect snapshot.

Camera dragging now handles movement before the interface processes it. You can start a drag over the HUD. Open menus and the journal block camera rotation.

**F4 cycles through four styles.** Pixel starts at 640 × 360. Fine pixel uses 960 × 540. Both keep the interface sharp and use small contact shadows under villagers. Classic brings back dynamic shadows at up to 900p. Full quality uses the window resolution with 2× MSAA and longer shadows. These choices last for the session. Switching keeps the same village, camera and simulation clock.

Press **F2** while walking for live FPS, average milliseconds per frame and draw calls. F3 opens the paused inspector. On a Mac keyboard you may need Fn with the function keys.

Press Escape for **53 · Bread wages** or **7 · Scarce fuel**. Open F3 and select Matilda (8) in village 53. Look below her food and justice information for primary earnings, returns to work and the latest apprenticeship comparison when available. Approach a carpenter at the workshop and press E to fund a plane. A purchase changes access to work. The research run with five extra coins is a separate staged comparison. [Bread study](bread.md)

Press Escape and choose **53 · New trades** or **9 · New trades**. Approach a carpenter in the workshop and press E. Select the option to buy a plane for four coins and confirm. Talk to the owner to check remaining uses. Press J for the receipt. The original **53 · Matilda** keeps the M63 rules. Both modes share the existing save slot. [Research notes](productive.md)

M63 adds [trade experiments](../Observatory.html) under M63 trade. Ordinary gameplay and saves stay unchanged.

M62 adds an [offline earnings study](../Observatory.html) under M62 wages. The Observer keeps M61 gameplay and the same save slot.
Unzip the download and open **Village Observer.app**. Keep the app intact. It includes Godot and the Rust simulation for Apple Silicon and Intel Macs running macOS 11 or later. It runs offline. This development build is ad hoc signed without Apple notarization. If blocked, use System Settings → Privacy & Security → Open Anyway only if you trust the source.

## Walk the village

You start in the workshop in blue and gold. WASD moves relative to the camera. Hold Shift to run. Drag to orbit and scroll to zoom. Escape or Space pauses. The world clock runs at 12×. Walking covers 1.4 metres and running covers 3.2 metres each real second.

Press E beside Thomas to give him a coin. To find bread, go a little toward the camera, turn right through the gap beside the barrel and approach the striped stall. Press E, choose the loaf and confirm. Move closer if the prompt is absent. Reach, stock and price are checked again after a village minute. Try the workshop door or an unattended carpenter’s plane. Carrying the plane does not transfer title.

F3 pauses for read-only inspection. Choose a name to see activity, position and health. The clock and experimental interventions are controlled by headless tools. The old controls are archived with M23.

## Development

Build with Rust 1.85.1 or newer using `cargo build --release --locked`. Open visual/project.godot with Godot 4.4.1. User arguments after `--` include `seed=7 scenario=control`. Use `scenario=lost` for a loose plane. The local helper uses `village field 7 control`. Each line is a JSON array of frame count (0–3600), X, Z, run boolean, action name and target ID. Replies have a little-endian four-byte length and JSON payload. See observatory/field.py. Use `village observer` for legacy experiments.

Godot Engine license and third-party notices https://godotengine.org/license/

## Watching a shift

Look beyond the workshop for workers leaving their station empty-handed, collecting a bundle and carrying it back. F3 shows the current task. A shift can include several trips. Thomas and William stay near the bench while working. Meals, breaks and visits also have their own poses. Some people can spend the entire opening hour in one place.

## What changed?

Press **J** for the last 12 completed actions this session. The journal shows the number of older entries dropped. Press **F3** for private details, including changes in trust. Scroll inside the left panel to see both outcomes.

- **Replay of your movements** follows the same inputs in a second village where you waited one minute instead of acting. It ends at your next completed action or after one village day.
- **Forecast** compares two copies in which you stay put for 24 village hours after that action or wait. Continuing to play can change the outcome.

Try buying bread immediately in the starting village. Then press **Escape** and choose **Village 48**. This starts over and clears your journal. Walk straight to the striped awning, buy bread and press F3. In the historical M26 replay the purchase at 10:02 left seven loaves. Margaret missed breakfast at 07:08 the next day. The current edition uses different decision rules.

The headless input [0,0,0,false,"restart",48] restarts in village 48. Substitute 7 for the original opening. Both use the control setup.

F3 shows the selected villager’s hunger and fatigue, the last need they chose to address, their plan and what would make them reconsider. A task can finish or be interrupted between decisions. The inspector exposes private information for testing only.

## Follow William in village 44

Press Escape and choose **Village 44 · Calm** to meet William and his employer Thomas. Escape and **44 · After the killing** start the same morning just after the player killed Thomas. Starting over clears your journal. Press F3 and choose William for his immediate response and subsequent plans. The village clock pauses while inspecting. [Read the full day](https://zackharley.github.io/living-village/#crisis) without waiting through it in the game.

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

In the Escape menu, choose **7 · Public handout** or **7 · Concealed**. Open F3 and select William. Public starts with ten food leads and Concealed starts with zero. The inspector shows up to three sources with ages, the total number of current leads and recent interactions. Restarting clears the current session. The player can move and intervene. [Compare the recorded runs](shortage.md).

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

M50 opens Living village 7. Escape also offers Aftermath in 44, Failed harvest in 7 and Matilda in 53. Earlier scenarios retain their earlier rules. F5 replaces one local save under ~/.living-village/m50.json. F9 restores the world, journal and pending comparisons. Use Fn with the function keys if macOS handles them. Loading discards subsequent progress. Camera position is separate.

Press E near Thomas to talk, request permission or offer a tool. Return to meet the borrower for repayment. At market, haul supplies for one coin when there is room or donate a personal loaf. At the Hall, submit firsthand evidence or ask about an order. Check J for local information and F3 for private decisions. The player can move and act without managing the settlement.

## M60 · Following an incident

The default Living village, Aftermath, Matilda and Failed harvest use the new rules. Escape → Aftermath starts with Thomas dead at 10 am. Stay still to compare William’s first hour with [the trial](community.md). Walking closer can change how dangerous William thinks the workshop is. Use E to talk to a neighbour about household ties or outstanding responsibilities. J shows local news. The workshop can require cleaning after removal. The chapel trip and priest’s work run in the simulation without a dedicated carrying animation.

F5 replaces ~/.living-village/m60.json and F9 restores it. M50 saves remain in their own slot. Earlier experimental scenes retain their old rules.

## M61 · Finding help

Escape opens four additional murder scenarios. In 34 and 68, watch who William asks for help after the morning killing. In 25 and 75 there is no priest. Follow the carrier to the chapel, where J shows how many people await burial. E can reveal an accepted duty. To follow a whole day without waiting, open [the Observatory](https://zackharley.github.io/living-village/#society) and select a village. The trial keeps the player still. Your movements and interactions may change events.

F5 and F9 use ~/.living-village/m61.json. The M60 slot is untouched. A witness's private decision scores are available in the study, not through player conversations.
