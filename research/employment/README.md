# Do repeated delays justify changing trades?

Exploratory replay of [M70](../../docs/productive.md) on commit 76254c5. The Rust program runs outside the game. No rules were changed in the released app.

[116 decisions](changes.csv) · [Paired outcomes](trials.csv) · [Village 2](village2.csv) · [Replay code](review.rs)

## What triggered the changes?

Among 490 NPCs in ten ordinary productive villages, 114 residents started 116 local apprenticeships in 30 days. Two switched twice. The separate older shortage rule is excluded. Of the 116 starts, 102 followed only failed recipe checks, 12 only plane failures and two a mix. The failed attempts spanned less than four hours for 94 starts, including 69 of the 76 departures from forestry. Span measures first to last failed attempt in the current streak. It does not measure total time out of work.

## Change one rule

For each scheduled forester turn, suppress only the new mentor switch if the first failure in an unbroken streak was less than 1,440 minutes ago. Successful primary work resets the streak. Other work, spending, investment, old training rules and natural renewal remain available. Nobody receives new information. The intervention affects all foresters at once, so it can change other residents’ choices.

| Ten villages | Day | Starts | Forestry exits | Wood produced | Loaves made | Cumulative deaths out of 490 |
|---|---:|---:|---:|---:|---:|---:|
| Ordinary | 30 | 116 | 76 | 23,399 | 135,969 | 0 |
| Ordinary with delay | 30 | 32 | 0 | 31,982 | 158,032 | 0 |
| Slow forest | 30 | 155 | 106 | 6,592 | 51,345 | 436 |
| Slow forest with delay | 30 | 160 | 87 | 8,921 | 68,894 | 0 |
| Slow forest | 60 | 156 | 107 | 6,657 | 51,717 | 490 |
| Slow forest with delay | 60 | 183 | 93 | 16,325 | 122,691 | 0 |
| Slow forest with delay | 90 | 203 | 102 | 23,788 | 194,923 | 0 |

Village 2 had one death by day 30 and 49 by day 60 under slow growth. Between days 25 and 26 its living carpenter count fell from seven to two and bread production resumed. That observation does not explain the recovery by itself. Test delivery timing and worker allocation separately. In ordinary village 53 the all-forester delay left Matilda a forester with 208 coins instead of a miller with 355. Broad interventions alter competition. Compare against one-person interventions before judging household welfare.

The experiment demonstrates sensitivity to timing. It does not prove that a fixed wait is optimal, that foresters anticipated renewal or that deaths were all due to one cause. The same ten seeds informed the hypothesis. Test other seeds, durations and nonrenewing closures before adopting any rule.

## Reproduce from the repository root

Use Rust 1.85.1 and the M70 engine. The run checks world invariants at each 30-day checkpoint. All twenty unmodified day-30 cases matched the published M70 apprenticeship, bread, wood and death totals.

```sh
cargo build --locked --release --lib
rustc --edition=2024 -O research/employment/review.rs -L dependency=target/release/deps --extern village=target/release/libvillage.rlib -o /tmp/review
/tmp/review > /tmp/changes.csv 2> /tmp/outcomes
cmp /tmp/changes.csv research/employment/changes.csv
grep , /tmp/outcomes | diff - <(tail -n +2 research/employment/trials.csv)
grep -v , /tmp/outcomes | tr ' ' ',' | diff - <(tail -n +2 research/employment/village2.csv)
```

In changes.csv, practice includes starting proficiency. Primary shifts count successful primary work since opening or the last new apprenticeship. Names are local to each seed. Resident 8 is Matilda only in the village 53 comparison. In trials.csv, slow means five daily harvest opportunities instead of twenty. Checkpoints are cumulative. Village 2 rows are the ordinary switching rule with slow growth, sampled every 24 hours from 10 am.
