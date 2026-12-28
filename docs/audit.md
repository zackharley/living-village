# Why did Hugh go hungry in a full market?

At 20:31 on day 180, Hugh the carpenter tried to eat. The stall held 472 loaves. Each cost one coin. Hugh had none. At 08:17 the next day he tried again, then again at 19:38. Each time the stall still had hundreds of loaves and Hugh still had no money. This happened in the calm workshop scenario in village 0. We never removed bread in that run.

The purchase rule worked. The harder question is whether Hugh could have earned money or asked for help between meals. The audit records his attempts, not every opportunity. Tool loans do not provide food credit.

In that same village Edith tried to work at 09:42, 12:35 and 15:37 on day 181. Agnes was using the plane on the first two attempts and Peter on the third. All three delays have an explanation. Should Edith keep trying or look for another job?

## What the audit measures

Run `cargo run --release --locked --example audit`. Rust starts 50 people in seeds 0 through 99 and observes seven days from 10:00 on day 180. Each starting village runs four ways. Control stages a calm workshop. Witness stages a murder. Credit stages a market loan opportunity. Empty repeats control but removes all communal bread before every turn. Private bread remains. These are stress tests, not estimates of typical village life.

A meal episode starts with three failed attempts at the same site without eating in between. Other activities can intervene. A work episode requires three consecutive turns with the same waiting activity and site. Longer streaks count once. Each group keeps the first example from each of up to three seeds, with omitted counts. Times are minutes from midnight on day 180. The examples favour early seeds. Use seed, scenario, actor and time to reproduce a case.

The build fails if a completed turn shows ordinary work while the engine blocks work, or a failed meal with personal bread or an affordable loaf available at the stall. These checks inspect outcomes, reuse current rules and cannot establish that the rules are complete. Regression tests inject bad states. No LLM runs in CI. Review the compact examples before generalizing a rule.
