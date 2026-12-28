# The Living Village • The Carpenter’s Apprentice

This page describes the original standalone film. The current default export launches [Observer](observer.md).

Unzip the Mac download, open **The Living Village.app** and follow William in red. The silent scene loops automatically. Close the window or press Command-Q to quit. The universal build targets macOS 11 or later. It includes Godot and the simulation and runs offline.

This development build is ad hoc signed and has no Apple notarization. If macOS blocks it, verify the source before choosing System Settings → Privacy & Security → Open Anyway. You can also open the project in the official Godot 4.4.1 editor.

## What happened

On day 180 at 10:00 William sees the player kill Thomas at the workshop. He leaves immediately, reaches home at 10:36 and decides to report. At 11:01 he names the player at the hall. The attack happens off camera. The camera follows the aftermath through 11:15.

On launch the Mac app asks the bundled Rust executable to run the 50-person seed 7 witness scenario. It reads the result once and replays it locally. If the helper is unavailable the scene uses the checked-in recording. The editor also uses that recording. No saved village is changed.

The adapter samples once per simulated minute, including both endpoints. Each frame is indexed by person ID and contains site, destination, health and job. The scene tracks 21 people. The clock advances three minutes per second between the opening and closing shots. The script uses William’s recorded decisions for the cuts. Captions, camera, cast and scenery are specific to this run.

The simulation defines sites and travel durations. Godot supplies architecture, clothing, motion, weather effects and paths between sites. Travel is compressed and background figures can overlap or pass through props. The picture cannot establish line of sight or prove a witness was in a particular room.

## Run from source

Import visual/project.godot in Godot 4.4.1, open valley.tscn and press F6. F5 launches Observer. The assets are included. To regenerate the recording from the repository root, run the following commands.

```sh
cargo build --release --locked
target/release/village film 7 > visual/seed7.json
cargo test --release --locked --test film
```

Review the events and staging before replacing the recording after any rule change. The optional scenery generator uses Python, NumPy and SciPy. Run `python3 tools/build_valley.py` from the repository root to rebuild the terrain and chimney positions.

For a universal Mac build, install Xcode command line tools and Godot 4.4.1 export templates. With the Godot executable on PATH, run the following on macOS.

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
cargo build --release --locked --target aarch64-apple-darwin --target x86_64-apple-darwin
mkdir -p target/universal
lipo -create target/{aarch64,x86_64}-apple-darwin/release/village -output target/universal/village
cd visual
godot --headless --import
godot --headless --export-release macOS ../Village-Observer-Mac.zip
```

[Godot Engine license and third-party notices](https://godotengine.org/license/) • [Liberation typeface license](../visual/font-license.txt)
