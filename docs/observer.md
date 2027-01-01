# Village Observer · M112

Unzip the download and open **Village Observer.app**. Keep the app intact. It includes Godot and the Rust simulation for Apple Silicon and Intel Macs running macOS 11 or later. It runs offline. This development build is ad hoc signed without Apple notarization. If blocked, use System Settings → Privacy & Security → Open Anyway only if you trust the source.

You start in the workshop in blue and gold. WASD moves relative to the camera. Hold Shift to run. Drag to orbit and scroll to zoom. Escape or Space pauses. The world clock runs at 12×. Walking covers 1.4 metres and running covers 3.2 metres each real second.

Press Escape to restart. Choose a village number, the price a merchant pays per board and how much time to let pass before you take control at 10 am. The same people live through that time even when you skip ahead. Village 7 after 180 days at one coin is the default.

Try Village 53 on the first morning at one coin. Open F3 to inspect Hugh 4 around 10:07. Look for the last routine choice and competing options. Press E to interact and J for the journal. F2 displays performance and F4 cycles rendering modes.

In Village 48 compare the first morning with the 30-day opening. Nobody starts as a miller. The bread supply collapses even with plenty of grain. [Read the investigation](continuity.md).

F5 saves and F9 loads a single continuous game. Older saves stay in their previous slot. Use [M111](https://github.com/zackharley/living-village/releases/tag/m111) for earlier scenarios and saves.

Build with `cargo build --release --locked` and open visual/project.godot in Godot 4.4.1. Arguments after -- include `seed=53 scenario=birth`. Use birth, month or village for one coin and rich-start, rich-month or rich for six.
