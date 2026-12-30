# Observer rendering measurements · M70.9

The starting workshop in village 7, 50 characters, 1280 × 720, Godot 4.7.2 OpenGL compatibility renderer. This is Linux with Mesa llvmpipe software rendering on two CPU cores. These times help identify costly rendering work. They do not predict frame rates on Apple hardware.

| Camera yaw | M70.8 calls | Performance calls | M70.8 primitives | Performance primitives | M70.8 ms/frame | Performance ms/frame |
|---|---:|---:|---:|---:|---:|---:|
| 0.12 | 3,154 | 529 | 1,303,202 | 247,300 | 858.7 | 180.3 |
| 1.69 | 4,162 | 708 | 1,339,490 | 249,329 | 816.7 | 188.8 |
| 3.26 | 1,702 | 590 | 1,208,929 | 240,616 | 1,016.0 | 180.4 |

The renderer took 4.3–5.6 times less time per frame in this short comparison. The original ran with 2× MSAA and four shadow cascades. Performance mode uses no MSAA and a single 30 metre shadow map. Both ran at the same pixel count here. The 900 pixel scene height limit matters on larger windows. F4 restores the old quality settings while retaining geometry and communication improvements.

The old terrain had four large batches. We sorted whole triangles into ten metre cells by their centres and kept the replaceable workshop separate. The actual vertex bounds determine visibility. A multiset comparison checked all 243,100 triangles including winding, normals and colours. Rigid siblings now share a single vertex-coloured mesh. Moving joints, tools and food props remain independent.

The first compact motion reply implementation reduced a synchronous headless exchange from 1.91 to 0.83 ms averaged over 100 updates. The rendering table was recorded at that point, before reusing the worker and sharing path calculations. The rendering test freezes simulation input during each camera sample and continues animating. Its frame times exclude the pipe exchange. Time spent in the actual Mac driver, window compositor and steady play needs a physical Mac.

## Repeat

Build with `cargo build --release --locked` from the root. From visual, run `godot --headless --import` and then `godot --disable-vsync --script ../scripts/observer_bench.gd` on a display. For the old release copy the same benchmark script to its scripts directory and append `-- baseline`. Use the same display, window size and renderer. Each view has four warmup frames and 12 timed frames. Headless runs only measure exchange and scene update costs. The app caps at 60 FPS.

For a play check, open F3 after walking through the market, record FPS, resume, press F4 and repeat the same route. Compare at the same window size. The inspector pauses play.

## M70.10 · Pixel rendering

F4 cycles through Pixel (0), Fine pixel (1), Classic (2) and Full quality (3). Add `-- preset=1` to the benchmark command to select Fine pixel. F2 measures wall time while playing, including any FPS limit. The two pixel modes draw the world in a smaller viewport and enlarge it with nearest-neighbour sampling. A small ordered pattern softens colour bands. The interface renders separately.

In a short single-camera comparison at 1280 × 720 in the opening workshop, the Linux software renderer averaged 116 ms per frame in Pixel, 133 ms in Fine pixel and 205 ms in Classic. Each sample covered 12 animated frames after six warmup frames with the simulation held at the start. The two pixel modes used 184 draw calls compared with 535 in Classic. These are rendering costs on Mesa llvmpipe. Measure Mac performance in the app.

## M70.11 · Mac play report and recovery

One player reported 40–50 FPS in Pixel, under 30 in Fine pixel and under 20 in Classic and Full quality. Hardware, route and display size are unknown. Keep Pixel as the default. The first movement event now rotates the camera before UI handling. We still need a physical Mac measurement of trackpad latency.

A Linux stress run using 25,000 movement requests in each of village 7, wages 53, fuel 7 and control 7 completed without a Rust crash. The original Mac failure remains unconfirmed. The Godot test closes the pipe after a complete snapshot and compares the restored state byte for byte. A separate Linux process termination test exercised the missing reply path. The helper warning in the recovery test is intentional.

The initial M70.11 tag failed the packaged reconnect check on Godot 4.4.1. The failure also reproduced with that version on Linux. M70.11.1 holds a file open during helper launch to prevent the new input pipe from taking descriptor zero after Godot releases the previous error stream. The same forced disconnect test then passed on 4.4.1 locally.

## M70.12 · Pixel interface

Pixel is the design target. Draw the village at 640 × 360, the interface and palette at 1280 × 720 and scale the composite to the window. Fine pixel keeps its 960 × 540 world. This bounds the work on large displays. Text can look softer at fractional scales. F4 retains Classic and Full quality for comparison. A separate colour viewport at world resolution cost more in our test and was discarded.

Godot 4.4.1, Linux Mesa llvmpipe, 2560 × 1440 window, village 7. Use the repeat instructions above with `--resolution 2560x1440` before `--script`. Copy the updated benchmark to M70.11.1 for the baseline. Each angle samples 12 animated frames, followed by a separate 24-frame pause menu sample. Short software rendering runs vary. Measure the same route and window on Mac with F2 before drawing hardware conclusions.

| Frame time | M70.11.1 | M70.12 |
|---|---:|---:|
| Yaw 0.12 | 90.1 ms | 61.3 ms |
| Yaw 1.69 | 80.1 ms | 67.5 ms |
| Yaw 3.26 | 86.7 ms | 67.9 ms |
| Pause menu | 114.4 ms | 36.7 ms |

Paused draw calls fell from 240 to 52. Godot reuses the last village image until a new reply, quality change or resume. The menu remains interactive. A separate 300-iteration headless comparison of the old and new Observer scripts using the updated actor measured 0.531 to 0.001 ms per paused process call. That isolates skipped CPU work and excludes the cost of drawing the interface. Active scene updates averaged 0.544 and 0.291 ms respectively. Pixel skips joint poses outside the camera with a margin for limbs and props. It preserves movement, heading, gait, the plane holder and all simulation steps.
