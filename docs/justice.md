# Who spoke up for William?

Thomas tried to steal from William at 08:59 on the second day in village 7. Matilda (40) saw the attempt in the workshop. At 09:15 she named Thomas at the Hall. Nobody else filed a complaint about that attempt.

Another Matilda (43) tried to steal from Agnes (39) at the market that evening. Hugh (13) saw the attempt. At 06:54 the next morning Hugh had a loaf and would otherwise have shared it with Matilda. His memory of the attempt stopped him. Rose (25) also saw it and avoided talking to Matilda that afternoon.

[Compare villages](https://zackharley.github.io/living-village/#justice) · [Village 7 event log](../results/m40/witnesses.txt) · [All pairs](../results/m40/justice.csv)

## What changed over three days?

We ran the same 100 villages twice with the M39 public handout. Ten of the 49 villagers received six loaves each, everyone saw the distribution and the player stayed idle. Only the second run enabled the new responses. All 100 controls together reproduced the M39 totals.

| Outcome | Earlier rules | With social consequences |
|---|---:|---:|
| Successful thefts |432|424|
| Failed thefts |6180|6089|
| Threats |2302|2319|
| Nonfatal attacks |360|332|
| Killings |2|1|
| People who never ate |2097|2147|

There were 5,361 avoided conversations, 27 warnings at home, 24 otherwise eligible gifts withheld and four dismissals. The Hall received 2,935 statements. In 605 cases a second eyewitness reported the same incident. A threat and a subsequent strike are separate incidents. Reports take time, trust changes and people meet different neighbours. The comparison cannot isolate deterrence or establish that punishment would help. Offenders do not yet weigh the prospect of a complaint.

## What can a witness do?

An awake villager must be present with the offender and the target, with local visibility. The victim can also testify. Threats, nonfatal blows, coin theft and detected attempts to steal bread leave accounts. Successful stealth theft and unnoticed failures do not. Fatal attacks still use the existing death investigation.

A witness loses trust and gains resentment. For one day an account can prevent a conversation or a gift. The witness can warn a housemate in person at their shared home. A warning has a smaller effect on trust and cannot be filed or passed further. Sharing a home is the available proxy for family. If an employer sees an employee deliver a nonfatal blow, employment ends. The employee retains their trade.

Witnesses with combined honesty and empathy of at least 90, hunger and fatigue below 100, can leave a visit or break to go to the Hall or file while there. They can file once every twelve hours about a direct observation less than a day old. A filing occupies fifteen minutes. The Hall flags a second independent account. It does not decide guilt, issue sentences or notify the entire village. A person retains twelve accounts and the Hall retains 128 filings. F3 displays up to three accounts and a count of dropped records. Existing changes to trust can outlast the avoidance period.

## Replay the evidence

Run `cargo run --release --locked --example justice` for the pairs. Add `-- 7` for the selected event stream. The first number is the calendar day relative to the opening morning. The event number after # links to the numbers in brackets on subsequent rows. Event 480 leads to filing 487. Event 982 leads to 1281 and 1495. The example collects relevant events after each turn, before the recent history rolls over. The Godot equivalent is Escape, 7 · Public handout, F3. Moving or intervening can change the story.

Complaint.tla checks that hearsay alone cannot add a second witness in a three-person model. Rust tests exercise the actual visibility, reporting, dismissal and memory rules. Next, measure whether the same people bear the cost of both hunger and social exclusion.
