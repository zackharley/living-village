# Publishing a village study

Read [the current report](README.md) on GitHub. For the interactive edition, download [Observatory.html](../Observatory.html) and open it locally. No web service, AI or account is needed after download. All data, styles, scripts and the seed 7 Chronicle are embedded. The Library includes raw research notes and downloadable study files.

## Updating an edition

1. Add a new study under `docs/` and data under `results/m<number>/`. Use a distinctive name for any new CSV. During milestone changes update `observatory/milestone` to the new results folder name, preserving old results. The library includes each top-level Markdown note and every direct file in milestone folders. Keep large binary assets elsewhere.
2. Run `python3 observatory/build.py` from the root with Rust, Cargo and Python 3.10+. The script builds the checked-out engine, regenerates the Chronicle and comparisons, and produces both reading formats. The checked-in Linux binary is not used. The market, plane and workshop studies are historical snapshots. Run the individual study scripts described in their notes for new editions.
3. Review the Markdown table, add the generated files with the source changes and run `scripts/verify` with TLA_JAR set. It checks the edition against a fresh build. Run `python3 observatory/test.py` and `python3 scripts/chronicle.py Village-Chronicle.html` with Playwright and /usr/bin/chromium for browser checks. Commit the edition together. Git history retains prior interactive editions.

## Reading the evidence

`examples/observatory.rs` compares 100 villages of 50 people at day 180, 10:00. Each pair runs 30 days. The trust intervention clones the staged M18 credit queue, changing Margaret's trust from 59 to 60. The buffer pair adds a bread floor of 150 at the start of each hour. The murder pair compares witnessed killing with a calm workshop. The player stays idle.

The viewer records scheduled turns in seeds 6 and 7 for both credit pairs. Travel rows show the origin and intended destination. Hunger is the engine's numeric need, with higher values indicating greater hunger. Stock is communal. Coins are personal. The initial staging and hourly reserve additions happen outside turns. Row labels summarize observed state changes. Decisions in this viewer are observations, with no claim that an actor knew the alternate outcome. The embedded Chronicle separately covers the original seed 7 scenarios with bounded event history.

In runs.csv the first branch is trust 60 or murder. Output differences subtract the other branch. The ever columns count distinct bystanders with differences in activity (including site and destination), coins, hunger or personal bread inventory. Either combines activity and money. Hurt and dead exclude Thomas and the player. Aware counts other residents retaining a belief about Thomas. Reports counts retained filings. Board totals cover only elapsed experiment time. The folder name identifies the edition.

## Public site

[The Observatory](https://zackharley.github.io/living-village/) serves index.html and Village-Chronicle.html from the root of gh-pages. Keep Pages set to deploy from this branch. After the freshness check passes, the publishing job copies just the two HTML files and requests a Pages build. The Observatory embeds the research library and data. Treat all included material as public. Only main publishes. Milestone releases use tags on main. Check both the Observatory and Pages runs after deployment.

## Story review

Lead with a person's problem, the choice they faced and the result. Distinguish staged conditions from observed actions. The market stories are hand-written against the seed 6 logs. If the build flags an evidence change, inspect target/actions-6-trust-0 (loan) and target/actions-6-trust-1 (refusal), the cast and the 30-day comparisons. Update or replace the stories, evidence links and tests before recording the reviewed digest in observatory/reviewed.sha256. Keep the workshop introduction tied to the active timeline.

Write for someone meeting these villagers for the first time. Introduce each person by role. When two people could be “he”, “she” or “they”, name the person doing the action. Use the same name throughout a scene. Distinguish a journey from a delay and a decision from its outcome. Read each version on its own, including the event summaries, before publishing.

The investigation.sha256 check covers the evidence for villages 6 and 69. Review the examples and counts in the stories, tests and docs/investigation.md before accepting changed observations.

Review the Behaviour stories and examples in docs/audit.md and template.html before accepting changed audit.sha256. Run cargo run --locked --release --example audit to inspect the proposed JSON.

For the M22 player story, run `python3 observatory/interaction.py` after building the release binary. Review the timestamped actions in the generated JSON against the story before accepting a new interaction.sha256. The failed gift is a deliberate test through the local protocol. The player menu hides an unreachable recipient.

For the clock comparison run `python3 observatory/timing.py` after building the release binary. Review the four responses and the clock story against the new data before updating timing.sha256. Durations are derived from synthetic elapsed intervals.

For the playable sessions, run `python3 observatory/field.py` with the current release binary. Review the walk, stationary samples, transfer and both purchases against the lead story and docs/player-actions.md before changing field.sha256. The script also checks that each stationary forecast agrees with one day of continued play.

For M27 and later compare the generated routines.json, people.csv and purchases.json with the prior edition. Replay the selected seeds and actors as described in docs/routines.md. Review the narrative and screens in template.html and the generated Markdown before updating routines.sha256 (SHA-256 of the three files concatenated in that order). Keep the benchmark separate from the historical seven-day audit. The workflow makes no LLM calls.

Starting at M28 add a title and reviewed narrative to the new results folder in review.json. The Needs view compares these editions using the same 200 seeds. The M27 audit and M26 breakfast story use their historical evidence. Keep those editions intact.

For M32 replay `cargo run --release --locked --example crisis` and `cargo run --release --locked --example follow`. Compare the matched cases and the four histories with docs/crisis.md and the website before accepting the SHA-256 of crisis.jsonl followed by william.jsonl. Both examples use the playable constructor. The comparison switch disables only the additional wage strategy.

For the M32 shortage study reproduce examples/famine.rs. Review all five supplies in docs/famine.md and village 7 in the Food shortage view before updating famine.sha256.

M39 preserves the M32 study files and adds a combined M33–M39 experiment. Compare examples/shortage.rs and examples/dispute.rs output with docs/shortage.md before accepting the SHA-256 of shortage.csv followed by dispute.txt. The monthly table remains the M27–M32 benchmark. Current live purchases and input replays go into results/m39.

M40 keeps the M39 shortage and dispute examples as controls. Review the totals from examples/justice.rs and the seed 7 event links in docs/justice.md before changing justice.sha256, computed over justice.csv followed by witnesses.txt.

M50 combines M41–M50. Review examples/society.rs and examples/lean_year.rs against docs/society.md. The digest in society.sha256 covers their raw stdout concatenated in that order. The builder extracts households and the workshop trace. M40 controls remain in results/m40.

M62 follows earnings before the player arrives. See docs/earnings.md for the full replay commands. The two CSVs are snapshots. The builder checks all wallet identities and both cumulative horizons. Future gameplay changes should preserve these snapshots and record comparisons in a new folder.

M63 replays examples/boundary.rs and compares all 21 trials against results/m63/boundary.csv. See docs/boundary.md for the individual transaction stream. Preserve the snapshot when changing rules in later studies.

M70 combines M64–M70. The builder compares both outputs of examples/productive.rs --trace to results/m70. See docs/productive.md before revising the release snapshot.

M70.8 follows the bread supply chain. Reproduce the four examples in docs/bread.md. Review the seven departures and two Matilda paths before replacing the snapshots under results/m70.8. Keep the original M70 controls. The builder checks each CSV byte for byte.

Observer release tests use the same Godot 4.4.1 build as the Mac package. Run scripts/observer_test.gd against that version when changing the pipe. The deliberate disconnect should log a closed pipe warning and finish with Observer checks passed.

M71 compares 90 economic replays and tracks training in 20 of those conditions. See docs/collapse.md for the two commands. Verify all three snapshots and the day 50 comparison in village 2.

M79 follows temporary work and learning. Reproduce recovery and learn as described in docs/skills.md. Compare the original and experimental rules in the same supply condition.

For M86, regenerate orders.csv and agreements.csv under results/m86 with cargo run --release --locked --example orders and the agreements example respectively. The build compares both files and checks the original M79 controls.

For M90 regenerate audit.csv with the firm_audit example and firms.csv with the firms example under results/m90. Keep both controls and stage labels. Use one product row per world when aggregating.

M105 uses the town example with and without --deaths. Preserve the ordinary M90 cross-checks. Reproduce both files under results/m105.

M106 adds `cargo run --release --locked --example town -- --linked`. Check the four sets of rules in results/m106/linked.csv against the archived controls. Keep M105 unchanged.

M107 runs the inquest example. Keep results/m107/inquest.jsonl as the paired history for rules 0 and 3. Report work during the trial separately from earlier jobs. Follow the economic outcome review in docs/design.md when new anomalies appear.

M108–M111 run `cargo run --release --locked --example pathways`. Preserve the 100 opening snapshots and 270 matched trials in results/m111/pathways.jsonl. Compare the unchanged controls to the named M107 histories. The Lessons openings in Godot use the combined rules at six coins per board.

## M112

Run `cargo run --release --locked --example continuity` and compare results/m112/continuity.json. M60 field and purchase captures are frozen and hash checked. Use tag m111 to replay those two retired protocols.
