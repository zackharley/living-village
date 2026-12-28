# Village Observer • M23

Unzip the download and open **Village Observer.app**. Keep the app intact. It includes Godot and the Rust simulation for Apple Silicon and Intel Macs running macOS 11 or later. It runs offline. This development build is ad hoc signed without Apple notarization. If blocked, use System Settings → Privacy & Security → Open Anyway only if you trust the source.

## Choose the pace

Use the speed menu in the upper right or press **1–4** while playing. **Space** pauses and resumes. Changing speed while paused keeps the village paused. You can change speed during a walk. The countdown shows village minutes and seconds left.

| Key | Village seconds per real second | Time to walk to market in village 7 |
|---|---:|---:|
| 1 | 1 | 18 minutes |
| 2 | 12 (default) | 90 seconds |
| 3 | 60 | 18 seconds |
| 4 | 120 (previous pace) | 9 seconds |

These durations assume uninterrupted play. Villagers keep the same schedules at every speed. Local actions still cost a village minute. Observer has its own fast playback controls.

## Try a local action

Press **E** or click **Nearby** to pause and see what you can reach. Choose a person or object in the list, then click the action or press **Enter**. **Esc** closes the menu. You can also click a nearby person or a loose plane directly. Your character approaches and returns. Each attempt takes one village minute. Someone can leave before you reach them.

- Start in the workshop. Click Thomas and give him a coin. Choose the workshop door and close it. William is in the stockroom and disappears from the list. Open the door again to reach him.
- At market, press **E** and choose the bread stall. Check the price and your balance before buying. The loaf goes into your bag.
- When a carpenter is using the plane you must wait. To try the tool quickly, press **F3** at a stop, select **Plane at market**, choose **New village** with seed 7, then press **F3** again. Use **E** to pick up the plane. Set it down, take it again or return it to the workshop bench. You can travel with it. The owner keeps title.

## Walk to market

You start in the workshop as the person in blue with a gold hood. Press **W** to walk to the market. Leave immediately at 10:00 in village 7 and you arrive at 10:18. Wait a minute first and you arrive at 10:19. The villagers continue their own journeys as you walk.

Use **A / D** or the list to choose another destination, then **W** or **Walk** to set out. You can also click a location when its walking time appears under your pointer. Drag to orbit, scroll to zoom and press **Space** to pause or resume. Hover over someone at your location to see their name.

You follow the village roads to one of 30 locations. Once you set out you must finish the trip. There is no free steering, collision avoidance or conversation yet.

At a stop, click **Observer** or press **F3** to pause and inspect this same village. Choose a different seed or setup there. Use **Play** or **F3** to return to your character. The experiments below use Observer mode.

## Follow two workers at market

Choose **A trusted smith**, seed **7**, then **New village**. Press **Next** three times. In the four market experiments Next follows whichever of the two workers is due first when you have one selected. Other villagers continue acting. Scroll through Decisions for scores and the time-stamped history.

1. At 10:05 Alan 5, the smith, needs three coins for tools and has two. Margaret lends him one. Watch the obligation appear in Decisions.
2. At 10:10 William finds the tool stall empty and accepts a one-coin market job.
3. At 10:11 Alan reaches the forge, produces two iron and repays Margaret. Press **Back** to inspect the outstanding advance again.

Repeat with **Credit refused**. Only Margaret’s trust in Alan changes. Compare who buys the kit and who earns a day wage. **Last tool kit** gives both workers enough money. **One day job** starts with no tools for sale. Other villagers can replenish stock while the two wait.

The scenarios set up the queue, preferences and resources. The simulation resolves purchases, jobs, travel and repayment. See the [100-seed comparison](market.md).

## Watch William change plans

Enter seed **7**, choose **Plane at market**, and press **New village**. The camera follows William. In **Decisions**, compare the last options with the time-stamped history. Press **Next** on the banner to advance to his next scheduled turn. Other villagers keep acting between turns. Back rewinds the last step.

- **Plane at market** — Start at 10:00. William checks the market at 10:36, brings the plane back and produces two boards at 10:54.
- **Plane withheld** — Repeat with the same seed. The player still holds the plane at the market. William accepts a one-coin job there at 10:36.
- **Borrow a plane** — Margaret has the plane nearby. At 10:10 she agrees to lend it and William resumes his shift. Check Plane to see who still owns it.

The placements are staged. Decisions and travel use the running simulation. Other seeds can produce different outcomes. The [study](planning.md) covers 100 seeds.

## Follow the carpenter’s plane

Start on seed 7 with Workshop • calm. Select Thomas, open Plane and press Locate. The camera follows the tool. Click Find or View to leave that camera. The Plane tab shows legal ownership, physical custody, production totals since day zero and the last 16 tool events. Numbers beside events refer to causes in the village chronicle.

- Save the calm workshop. Kill Thomas and inspect Plane. William can find the plane while another person inherits it. Switch to Player and use Pick up, then To bench. Back undoes each action.
- Load the calm workshop. With Thomas selected, choose To bench. Select Player and pick up the plane. Choose a villager at the market and use Visit site to carry the plane away. Select Player again to Drop it. The original floor location stays fixed when the player travels.
- Pick up, Drop and To bench act as the selected character. They are developer controls and can be disabled by distance, travel, death or another holder. Reach uses sites, fixed workshop stations and the partition. No action automatically changes the legal owner.

## Compare two rooms

1. Start on seed 7 with Workshop • calm. Click View and Home in the workshop controls. The gold dots show William’s route home.
2. Click Shut. The line now goes through the yard. Click Open to restore the shortcut. While a stockroom journey is in progress its route is reserved and the door cannot change.
3. Select Witnessed killing and click New village. Read William’s Profile and Decisions. Compare with Closed door using the same seed. Both incidents start at 10:00 on day 180. The closed-door case stages the door before the attack.
4. The workshop uses sight lines and hearing range. Only the observer has access to the full event history. Hearing a crash creates a reaction without giving the listener a victim or suspect. Sound here is simulated information. The app is silent.

## Manual experiment

1. Start in the calm workshop on seed 7. Save the paused world in slot 1.
2. Select Thomas in the villager list. Choose Kill and confirm.
3. Select William and open Decisions. While the clock still reads 10:00 you can see why he chose to flee. His last routine scores come from a separate, earlier evaluation.
4. Press Run and 5× to follow him, or use +1 hr and +1 min while paused. At 11:01 check Village for his report.
5. Load slot 1. Give William a coin or remove market bread and compare the next day with the previous branch.

## Controls

- Enter a nonnegative seed up to 18 digits, choose a setup, then click New village. Daily life starts without the workshop staging. Eight setups recreate the M12 experiments. Closed door adds a tenth setup. Three setups stage a failed carpentry shift and four stage a market queue. The 50-person world starts after 180 days of preparation.
- Space toggles the clock. Each real second advances 1, 5 or 30 simulation minutes. The jump buttons pause and advance by a minute, hour, day or 30 days.
- Click a villager or select a name. F follows the selection, O shows the village, WASD pans, dragging orbits and scrolling zooms. If a building obstructs your view, rotate or zoom. The painted village is shared by all seeds. Rust sends timed paths. The workshop has two rooms. Other destinations use exterior points. People can overlap and pass through scenery.
- Profile shows condition, beliefs and ties. Decisions shows the last reaction, routine scores and up to 12 personal events. Village shows bread, reports and the latest 16 events. Each event number refers to the current branch. The world retains 2,048 events and displays an expiry count.
- Visit site moves the player through simulated travel time. The person can leave before you arrive. Gifts, injuries, killings and lies require a living target at the player’s site. Spread lie uses the player’s evidence to accuse Margaret and requires listener trust. Bread loss removes market bread once. Household supplies and future production remain.
- Back undoes up to 12 recent checkpoints. Each intervention, time jump and run creates a checkpoint, with additional points about every 15 simulated minutes during playback. New village and Load clear this history. The six manual slots survive those operations. All slots disappear on quit.

## From source

Build with Rust 1.85.1 or newer using `cargo build --locked --release` in the repository root. Import visual/project.godot with Godot 4.4.1 and press F5. To test from the visual directory run `godot --headless --import` followed by `godot --headless --script ../scripts/observer_test.gd`. The test should print “Observer checks passed”. The original film is still available by running valley.tscn with F6. See docs/visual.md for universal export steps.

Godot Engine license and third-party notices https://godotengine.org/license/
