# The Living Village

[Current plan · Validate one village before expanding trade](ECONOMY.md)
[Batch 1.1 · Employment design](EMPLOYMENT.md) · [Bread results and limits](docs/bread.md)

[Roadmap from M40 to a functioning village](ROADMAP.md)

**[Download Village Observer for Mac](https://github.com/zackharley/living-village/releases/latest/download/Village-Observer-Mac.zip)** · [Releases](https://github.com/zackharley/living-village/releases) · [Changelog](CHANGELOG.md) · [Release guide](RELEASING.md)

M111 uses a fixed 1280 × 720 Pixel interface and starts in Living village with [pixel rendering](docs/images/pixel-workshop.png). Press F4 to cycle styles and F2 for live FPS. [Performance measurements](PERFORMANCE.md). Press Escape and choose **53 · Bread wages** or **7 · Scarce fuel** for the experimental economy. Press E to talk or trade, J for local news, Escape to change scenarios and F5 or F9 to save or restore one game. Use main for current source. Each milestone release includes an Intel and Apple Silicon Mac app and a SHA-256 checksum. Builds are ad hoc signed without Apple notarization. [Mac instructions](docs/observer.md).

**M108–M111 · [Can a carpenter learn to bake?](https://zackharley.github.io/living-village/#pathways)** · [Study](docs/pathways.md) · [270 replays and 100 openings](results/m111/pathways.jsonl). Choose **3 · Learn 60d** and inspect John 44 with F3.

**M107 · [Why did Peter’s household go hungry?](https://zackharley.github.io/living-village/#inquest)** · [Evidence and design decisions](docs/inquest.md) · [60 replays](results/m107/inquest.jsonl)

**M106 · [How did Alan survive?](https://zackharley.github.io/living-village/#support)** · [Study](docs/support.md) · [120 runs](results/m106/linked.csv). Press Escape and choose **53 · +60d** for the integrated town.

**M91–M105 · [Who took over Thomas’s workshop?](https://zackharley.github.io/living-village/#town)** · [Study](docs/town.md) · [Daily results](results/m105/town.csv). The original Town buttons use M106 rules.

**M87–M90 · [What did a profitable workshop cost the village?](https://zackharley.github.io/living-village/#firms)** · [Audit and study](docs/firms.md) · [Accounts](results/m90/firms.csv). Compare **7 · Firms** with **7 · High board price** and press F3.

**M80–M86 · [Who gets the last load of firewood?](https://zackharley.github.io/living-village/#orders)** · [Study](docs/orders.md) · [320 replays](results/m86/orders.csv). Choose **7 · Bakery + scarcity** and press F3 for accounts.

**M72–M79 · [Who bakes when the bakers leave?](https://zackharley.github.io/living-village/#skills)** · [Study](docs/skills.md) · [320 replays](results/m79/recovery.csv). Choose **7 · Practice + scarcity** in the app.

**M71 · [Why did nobody bake?](https://zackharley.github.io/living-village/#collapse)** · [The people, the evidence and the limits](docs/collapse.md) · [90 replays](results/m71/collapse.csv)

**M70.8 · [The day all seven foresters quit](https://zackharley.github.io/living-village/#bread)** · [Evidence](results/m70.8)

**M64–M70 · [Five coins changed Matilda’s trade](https://zackharley.github.io/living-village/#production) · [Methods and limits](docs/productive.md)** · Press Escape and choose 53 · New trades.

**M63 · [Who pays when nobody buys boards?](https://zackharley.github.io/living-village/#trade) · [Trade rules and accounts](docs/boundary.md)**

**M62 · [Where did Matilda’s savings go?](https://zackharley.github.io/living-village/#earnings) · [Opening accounts and one-year tests](docs/earnings.md)**

**M61 · [Who will help William?](https://zackharley.github.io/living-village/#society) · [Results and limitations](docs/delegation.md)** · [Controls](docs/observer.md)

[Compare William’s day in 1,000 villages](https://zackharley.github.io/living-village/#crisis) · [Read the findings](docs/crisis.md) · Press Escape in the app to play both openings in village 44.

Move with WASD, run with Shift and use E within reach. Drag to look around. J opens your journal. F3 compares the effects of your actions. Escape lets you start over in village 48, where bread is scarce. The village clock runs at a fixed 12×. The experiments below document earlier versions.

**[Behaviour checks · Why did Hugh go hungry?](https://zackharley.github.io/living-village/#audit)** · [Method](docs/audit.md)

**[M19 · Investigate the loan](https://zackharley.github.io/living-village/#investigate)** · [Replay methods and findings](docs/investigation.md)

**[Open the Village Observatory](https://zackharley.github.io/living-village/)** · [Read the Chronicle](https://zackharley.github.io/living-village/Village-Chronicle.html)

**[Read the Village Observatory](observatory/README.md)** · [Interactive offline edition](Observatory.html) · [Study and publishing guide](observatory/guide.md)

Follow a missed meal in seed 6 across two timelines. For the interactive edition choose Download raw file, then open the saved HTML in your browser.

A local Rust research prototype. Start with the [M12 study](docs/m12.md), [original experiment report](docs/results.md), [design record](docs/design.md), [milestones](docs/backlog.md) or original [brief](VISION.md).
Run the [Observer sandbox](docs/observer.md), compare the [workshop cases](docs/workshop.md) or watch the [seed 7 film](docs/visual.md).
Compare how a [one-coin advance changes who works](docs/market.md) in the M18 market study.
Watch a carpenter [adapt to a missing tool](docs/planning.md) in three matched scenarios.
Read the [M16 plane experiment](docs/plane.md) to compare custody, inheritance and workshop production.

## Linux and source builds
The download includes a Linux x86-64 build. From the extracted village directory run `./bin/village serve 7` or `./bin/village play 7`. If needed, run `chmod +x bin/village`. For a source build follow the steps below.
Use Rust 1.85.1 or newer. Cargo needs the locked dependencies once. The release executable includes the inspector and needs no network service.

```sh
cargo build --locked --release
target/release/village serve 7
```

Open http://127.0.0.1:7878 locally. The world pauses on day 180 at 10 AM. Apply the witnessed attack, advance seven days and select a report in the chronicle. Follow its numbered links and inspect William (#2). Save this branch, select snapshot 0, restore and try concealment. Save and restore operate in memory with 32 slots including the initial state. Replay restores the **last saved or loaded** slot and runs one day. All tabs share one process. Run locally only. The server accepts loopback host names and has no authentication.

## Commands
Run from the project root after building. The default seed is 7.
```sh
target/release/village play 7
target/release/village compare 7 7 > branches.jsonl
target/release/village dump 7 witness 7 > world.json
python3 scripts/trace.py 11 < world.json
python3 scripts/trace.py 1 down < world.json
target/release/village replay 7
target/release/village sweep 0 1000 7 | python3 scripts/analyze.py
cargo run --release --example paired
target/release/village profile
cargo run --release --example memory
cargo bench --bench scale -- --quick
```

Play reads one command per line. IDs and array offsets start at zero. Try **go 1**, **look**, **wait 60**, **kill 1** when Thomas is nearby, then **hide** or **talk 2** if William is there. Also available are **attack ID**, **gift ID**, **steal ID**, **lie LISTENER SUSPECT**, **hire** at a work site, **work**, **buy GOOD** in the market, **accuse ID** and **report** at the hall. Talk exchanges the strongest available testimony. Lying changes a suspect in a known incident. The player controls their own movement and testimony. End with EOF. Use the inspector or dump for unrestricted access.

Compare prints one record per treatment. Dump takes seed, treatment and elapsed days. Both use a staged workshop intervention. Sweep takes first seed, count and elapsed days. Run **alive**, **alone**, **witness**, **natural** or **hide** in dump. The Rust library exposes World::new, advance, step, player and scenario. JSON snapshots include the queue. Load only trusted snapshots from the same build. The state fingerprint is FNV-1a over serialized bytes for replay checks.

## Checks
Use Java 21 and [TLC 1.7.4](https://github.com/tlaplus/tlaplus/releases/download/v1.7.4/tla2tools.jar), SHA-256 936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88. Install rustfmt.

```sh
TLA_JAR=/absolute/path/to/tla2tools.jar scripts/verify
# Optional, with a fresh inspector running, Chromium and Python Playwright
python3 scripts/ui.py
```

The Cloud session has a local build in target/release. To rebuild here with the temporary session toolchain, export RUSTUP_HOME=/tmp/rustup, CARGO_HOME=/tmp/cargo and prepend /tmp/cargo/bin to PATH. TLC is in /tmp/tla.jar. Use the normal toolchain instructions on a fresh machine.

## Read a simulation as a story

Open Village-Chronicle.html in a browser for the seven days after the intervention in seed 7. Switch timelines to compare outcomes. Select William under Follow, then expand his report on day 180 at 11:01 to see the earlier decisions and observations. The chronicle is an observer view, with spoilers. Following someone includes mentions by other people.

Generate an offline edition with another seed and duration, for example 42 and 14 days.

```sh
bin/village chronicle 42 14 > chronicle.html
```

In the local inspector, choose **Read chronicle** to open the current snapshot in another tab. Refresh that tab to read the updated history. To reproduce the layout test, run `python3 scripts/chronicle.py Village-Chronicle.html` using the bundled seed 7 edition and the same browser dependencies as the inspector smoke test.

## M12 • Situational awareness

Run `bin/village serve 7`, select William and apply the witnessed attack. Advance one minute to inspect his response, or open [the included chronicle](Village-Chronicle.html) in a local browser. Use **threaten ID** in play when the target is nearby. The study uses one pre-incident world per seed and eight treatments. The earlier five-case comparison and sweep are still available.

```sh
bin/village study 7 1
bin/village study 0 1000 | python3 scripts/study.py
bin/village dump 7 intimidate 1
bin/village dump 7 witness 7 | python3 scripts/trace.py 11
```

See [the study](docs/m12.md) for case names, assumptions, commands and results. The files directly in results and docs/results.md describe the pre-M12 baseline. New figures are in results/m12.
