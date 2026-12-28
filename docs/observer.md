# Village Observer • M25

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
