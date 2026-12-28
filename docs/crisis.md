# M32 • William’s day after the workshop killing

William was a carpenter employed by Thomas. The player killed Thomas at 10:00. William could no longer work safely in the workshop. Did he have another way to pay for dinner?

In village 44, William froze. Someone reported the death at 10:20. Without the new option William spent much of the day looking for company, had no money and never ate. He reported the killing himself at 06:28 the following morning. In the paired run he earned a coin at the market at 21:33, ate at 22:33 and reported at 05:11. That is one case. The outcomes vary with the village.

[Choose a village](https://zackharley.github.io/living-village/#crisis) · [All four outcomes by seed](../results/m32/crisis.jsonl) · [Four personal histories](../results/m32/william.jsonl)

## The next 24 hours

Start from the same playable world four times for each seed from 0 to 999. The player remains nearby. In order, the four columns in each data row represent a calm workshop, a threat against Thomas, the killing with the new option, and the same killing with only the option to seek safe wages disabled. An application still requires a free job and a safe arrival. Any villager can apply. A shift lasts 55 minutes and the wage settles when work starts. The market offers a single job per six-hour window. This experiment changes who competes for those jobs.

| Villages where the following happened | Calm | Threat | Death | Death without the new option |
| --- | ---: | ---: | ---: | ---: |
| William had no meals | 0 | 0 | 10 | 203 |
| William worked as a carpenter | 955 | 963 | 0 | 0 |
| William took a market shift | 348 | 389 | 342 | 0 |
| William worked as a farmer | 0 | 0 | 500 | 500 |
| At least one of the 48 neighbours reached high hunger | 17 | 16 | 263 | 684 |

In 193 pairs William ate only when the option was available. In ten pairs he ate in neither run. Nobody cleared the scene, so no boards were produced after the murder. All 500 cases of William doing ordinary work after the death involved farming. An existing rule makes an employee switch to farming upon learning of an employer’s death if the employee’s ambition is below 50. This sharp cutoff deserves review.

William froze 667 times, chose to report immediately 264 times, called for help 47 times and fled 22 times. A decision to report can precede the actual filing by the journey to the hall. William filed within one day in 999 villages, with a median of 131 minutes among filings. In village 637 someone else reported after 30 minutes and William never filed within the day. In village 7 he filed after four minutes.

High hunger means at least 120 at a scheduled turn among the villagers other than Thomas and the player. The engine has no starvation damage transition. A day without eating cannot establish that a character would die. A visit is an activity label and does not establish that two people spoke. The bystanders field counts those with reduced health at the end. The study does not infer who caused an injury from that field.

## What changed since M27?

We also repeated the 30-day, 200-village test after each milestone. These measurements use the physical game calendar with no player actions. Earlier releases have different warmups, so the results reflect combined changes.

- **M28** gives danger and severe needs precedence at task boundaries. Sleep reduces fatigue and stress recovery carries elapsed time across updates. The 229 two-day meal gaps in M27 disappeared. The new timing still allows short repeated rests.
- **M29** breaks up repeated work attempts. An alternative job is checked at the market. Three failures trigger a new strategy, mechanically limiting long waiting streaks. A pause can still leave someone unpaid.
- **M30** anticipates food costs using private inventory, projected hunger and the last local price. A spare loaf requires enough money to keep the current price of another in cash. Failed meals rose from 1,469 to 3,453 even as time at high hunger fell by 91%. Purchases moved earlier and stalls could run out. A separate experiment would be needed to isolate the effect of holding reserves.
- **M31** preserves commitments when relationship memory is full. The initial prototype forgot all original obligations during warmup in seeds 7, 48, 77 and 101. With retention, 126 people made 594 requests and received four gifts of bread across the 200 villages. A request requires a trusted person nearby. The donor weighs trust, affection, obligation, empathy, loyalty, self-interest and personal hunger. Review refusals separately from the availability of spare loaves.
- **M32** separates local safety at the market from memories of the usual workplace. It also fixes a duplicate calendar entry. In village 243 an actor caused a death while acting and received an immediate interruption plus an ordinary follow-up. The new guard leaves only the emergency ticket. Interrupt.tla and Refuge.tla model these bounded contracts. Rust tests replay a minimal confrontation, a local threat and the paired dinner case.

[Inspect the monthly comparison](https://zackharley.github.io/living-village/#needs). The calm M31 and M32 results match. In M32 no villager went 48 hours without a meal in these runs. There were still 3,285 unsuccessful meal attempts, including 3,026 with an empty stall.

## Reproduce

Run `cargo run --release --locked --example crisis` for 1,000 matched sets, or append `-- 10` for the first ten. Each JSON line contains the seed and four records. Report times are minutes after the incident. The first response belongs to Thomas in the threat case and William in the death cases. The player does not take further action. Run `cargo run --release --locked --example follow` to reproduce each scheduled turn for William in the four featured villages. A travel row shows the point of departure. The plan field can persist while a task is underway. The blocked field describes William’s usual trade.

Use `village field 44 audit-witness` or pass `-- seed=44 scenario=audit-witness` to the Godot project for the same opening. Substitute audit-threat for the nonfatal version. Moving or acting can change the result. The other archived studies retain their original rule sets.

## The ten days William missed every meal

Repeating the turn trace with the seed list in `examples/follow.rs` set to `[107, 405, 616, 758, 782, 840, 846, 905, 937, 963]` showed two different problems. In nine villages William had zero coins at every recorded turn and never tried to buy a meal. In village 107 alone, the log marked 32 visits while he went hungry. In village 937 he had money and tried to eat twice. Both attempts ended with “no food”. Counting failed attempts alone would miss the first nine people.

Next tests should examine repeated visits without help, why reported deaths never lead to scene clearance in these runs, and whether the effect on other job applicants is fair.
