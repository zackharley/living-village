# Who gets paid when a neighbour spends a coin?

At 06:35 on the first morning in Village 53, Agnes 20 spent one coin on a local service. Edith 22 took the order at the market that same minute. The payment stayed with the market for an hour. At 07:35 Edith finished the job and received the coin. The numbers after their names distinguish residents who share a first name. Edith 22 is a different person from [William's relative Edith 32](HOUSEHOLDS.md).

The work takes real time. Its purpose is deliberately abstract. No clothes appeared in a bag and no character got a happiness bonus. The experiment asks whether an additional way to spend and earn money helps people keep buying necessities before we build those other industries.

## What happened after 180 days?

Eleven villages started with 49 NPCs each and an idle player. We ran each at two prices for exported boards and five service settings. Each price column counts survivors out of 539 starting NPCs. The same residents appear in multiple comparisons.

| Spending policy | One coin per board | Six coins per board | Completed jobs across both prices |
|---|---:|---:|---:|
| Services off | 36 | 162 | 0 |
| Low spending | 43 | 165 | 1,301 |
| Standard spending | 41 | 164 | 1,707 |
| High spending | 42 | 171 | 2,597 |
| Standard with higher import costs | 38 | 164 | 1,442 |

**Another way to earn money helped some residents. Most still died.** Standard spending increased combined survival from 198 to 205 out of 1,078. The runs are paired scenarios. Their differences don't establish a reliable effect size across other worlds.

### Where the money went

At six coins per board, customers prepaid 5,619 coins. The market refunded 68, paid 4,290 to workers and spent 1,261 outside the village. No payment was pending at the final check. Of 231 residents who completed a commission, 51 never received a business wage or casual market payment during the run. This includes residents who died. A one-time payment counts.

Among households with living members at the end, 70 of 79 had received pay from at least two sources through a surviving member, compared with 40 of 82 without services. These are cumulative sources, so they can include jobs long since lost. The largest payer in each village still accounted for about 73% of aggregate earnings, down from 77%. The local market counts as a single payer even when several customers funded its jobs. Gross domestic transfers rose from 272,811 to 282,537 coins. Bread purchases by residents fell slightly from 64,875 to 64,688. Counting transfers alone overstates the benefit when money passes through an intermediary.

**At one coin per board, service jobs dried up.** Across all eleven standard villages, 47 commissions had been completed by day 30. The count was still 47 on day 180. No external coins came in during these runs. The economy paid 16,882 coins out. A resident can pass an existing coin to a neighbour, but that cannot replace coins spent on imports.

### A village that failed to recover

In Village 1 at the low bid, all seven commissions finished by day seven. At the day 30 check both the control and the services run had eight living NPCs. The control still had two firms, the services run only one.

| Day at 10 am, services enabled | Firms | Living NPCs | Market loaves | Treasury coins |
|---|---:|---:|---:|---:|
| 57 | 0 | 4 | 200 | 4,171 |
| 90 | 0 | 3 | 49 | 4,170 |
| 120 | 0 | 1 | 12 | 4,167 |
| 180 | 0 | 0 | 0 | 4,166 |

The control ended with one firm, four residents and 208 loaves. The comparison does not tell us why nobody reopened a business. [Issue 6](https://github.com/zackharley/living-village/issues/6) tracks the closure, knowledge and investment decisions. In other villages the comparison went the opposite way. Villages 7 and 0 each retained four residents with services after losing everyone in the control.

## B5 · Follow the money

[Raw data](services.csv) includes days 7, 30 and 180 at 10 am. [The audit](../../examples/services.rs) streams receipts before the game discards old history. Each day it reconciles every cash account with the receipts, checks the sum against world cash and checks that every prepaid coin is pending, refunded, paid to labour or spent externally.

* Run `cargo run --release --locked --example services` to reproduce the 110 trials. The off runs use the B1–B4 Target policy. CI compares survival and bread purchases to that study and reproduces the new CSV.
* Run `cargo run --release --locked --example services -- 53 6` to print the weighted payment network for Village 53 at the high bid. Each line gives total coins, payer, recipient and purpose.
* Run `cargo run --release --locked --example ledger -- 53 6 7 22` for Edith's first week of receipts. The commission settlement names the customer, agreed wage, start and completion.

Counts and transfers accumulate from opening unless they describe balances, current households or living residents. Ordered and refunded count coins. Expired and cancelled count orders. Domestic volume includes both transfers through escrow and household transfers. Divide volume by average cash (cash_days divided by day) for turnover over the interval. Idle30 counts cash in accounts with no outgoing coins in the last 30 days, including inactive estates. It cannot identify individual coins. The largest payer metric uses wages, commissions and casual work. Lodgers count separately.

## B6 · What creates demand?

The review build enables the standard setting. When a resident visits the market with hunger below 69 and no outstanding personal claim against them, they can place one order per calendar week. The proxy uses only personal coins. It preserves fourteen loaves at the last observed price, initially one coin per loaf. Household food funds cannot be spent on services.

The standard allowance takes 60% of last calendar week's earned income above seven loaves plus 5% of current personal savings above the reserve. Low uses 20% and 1%, high uses 90% and 15%. Only business pay, casual work and completed commissions count as earnings. Spending is capped at four coins and the available surplus. Six equal shares represent clothing, shelter, household goods, care, recreation and transport. Turning off a category removes its share before rounding down to whole coins. All six are abstract today. These settings are experimental.

## B7 · What creates a job?

The account starts empty. A paid order creates one offer. A resident checking the market for work can take the oldest eligible order from someone else. Commission work takes priority over the existing casual job at that decision. The worker must be present, alive, below 100 hunger and below 120 fatigue. The order creates no permanent employee or shift.

Unclaimed offers expire after three days. Interrupted work or death of either party refunds the whole order. Completed work pays once through a contract and obligation. Imported supplies cost 25% of the order, rounded down, or 75% in the import experiment. The remainder pays the worker and qualifies for household contributions. Each coin of wages represents one hour of work. This links import costs to task duration, so the higher import arm also changes worker availability. Small orders often incur no import cost. No local materials or retained profit are assumed. The account cannot borrow, promise unfunded work or go negative. It can run out of orders. Insolvency of a leveraged firm is outside this experiment.

[Tests](../../src/services.rs) cover spending limits, categories, eligibility, interruption, death, expiry and reload. [The finite model](../../spec/Commission.tla) checks one prepaid order with a refund or a split settlement. Earlier review saves without service state require a new world. The player has no service controls yet.
