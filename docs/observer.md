# Village Observer • M13

Unzip the download and open **Village Observer.app**. Keep the app intact. It includes Godot and the Rust simulation for Apple Silicon and Intel Macs running macOS 11 or later. It runs offline. This development build is ad hoc signed without Apple notarization. If blocked, use System Settings → Privacy & Security → Open Anyway only if you trust the source.

## First experiment

1. Start in the calm workshop on seed 7. Save the paused world in slot 1.
2. Select Thomas in the villager list. Choose Kill and confirm.
3. Select William and open Decisions. While the clock still reads 10:00 you can see why he chose to flee. His last routine scores come from a separate, earlier evaluation.
4. Press Run and 5× to follow him, or use +1 hr and +1 min while paused. At 11:01 check Village for his report.
5. Load slot 1. Give William a coin or remove market bread and compare the next day with the previous branch.

## Controls

- Enter a nonnegative seed up to 18 digits, choose a setup, then click New village. Daily life starts without the workshop staging. The other eight setups reproduce the M12 experiments. The 50-person world starts after 180 days of preparation.
- Space toggles the clock. Each real second advances 1, 5 or 30 simulation minutes. The jump buttons pause and advance by a minute, hour, day or 30 days.
- Click a villager or select a name. F follows the selection, O shows the village, WASD pans, dragging orbits and scrolling zooms. If a building obstructs your view, rotate or zoom. The painted village is shared by all seeds. Paths and physical positions illustrate the simulation’s site graph. People can overlap and pass through scenery.
- Profile shows condition, beliefs and ties. Decisions shows the last reaction, routine scores and up to 12 personal events. Village shows bread, reports and the latest 16 events. Each event number refers to the current branch. The world retains 2,048 events and displays an expiry count.
- Visit site moves the player through simulated travel time. The person can leave before you arrive. Gifts, injuries, killings and lies require a living target at the player’s site. Spread lie uses the player’s evidence to accuse Margaret and requires listener trust. Bread loss removes market bread once. Household supplies and future production remain.
- Back undoes up to 12 recent checkpoints. Each intervention, time jump and run creates a checkpoint, with additional points about every 15 simulated minutes during playback. New village and Load clear this history. The six manual slots survive those operations. All slots disappear on quit.

## From source

Build with Rust 1.85.1 or newer using `cargo build --locked --release` in the repository root. Import visual/project.godot with Godot 4.4.1 and press F5. To test from the visual directory run `godot --headless --import` followed by `godot --headless --script ../scripts/observer_test.gd`. The test should print “Observer checks passed”. The original film is still available by running valley.tscn with F6. See docs/visual.md for universal export steps.

Godot Engine license and third-party notices https://godotengine.org/license/
