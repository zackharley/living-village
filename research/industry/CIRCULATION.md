# William earned enough. Why did Edith starve?

Edith 32 was the head of a four-person household in Village 53. William, John 17 and Matilda 47 were her kin. They shared a home. The game gave each a separate purse.

When merchants paid one coin per board, none of the four had earned a business wage by the seventh elapsed day. All four were out of cash. Edith started the first morning with 15 coins and two loaves. She earned one coin from a market job. She ended 46 turns looking for work. Her hunger last fell to zero at 09:41 on day seven. She died at 18:35 on day thirteen. The market still held 201 loaves.

When the price rose to six coins, William found work in the joinery. After seven days he had earned 58 coins and still had 56. Edith had zero. She died on day fourteen.

The family could share bread through a pantry. For direct cash help, the game required a specific encounter at the market. We counted 59 turns when Edith was hungry, had no bread or coins and was within sight of William with at least three coins. All 59 occurred at home. On 26 of those turns neither was sleeping. This measures opportunities immediately before Edith's turn, without claiming either person noticed the other's finances.

## Letting the family leave cash at home

In an experiment, family members at home left coins above four in a household purse and could draw enough to reach two. Lodgers kept their money separate. The purse held actual savings even when the earner was out. This deliberately strong sharing assumption ignores consent, relationship quality and inheritance.

At six coins William had deposited 51 coins by the first week and Edith had drawn ten. By day 180 Edith was alive and had earned 76 coins in business wages herself. At one coin the purse postponed her death by about two days. Nobody in the household had steady work.

Across eleven villages at six coins, the number alive after 180 days rose from 100 to 121 of 539. At one coin it rose from 39 to 43. Sharing helped individual families. It did little for households without income.

## Where the jobs went

There were two medium buildings, each with four potential positions. The joinery pays two coins for a batch and buys one unit of wood for one coin. At full skill, two boards bring in two coins at the low bid. The firm would lose one coin before daily overhead, so the opening plan funds no carpenters. This is a reasonable outcome.

One bakery batch makes up to 14 loaves and pays two coins. A baker can produce enough for several households while earning enough to buy only two loaves at the usual price. The other source of pay is a single one-coin casual job per three-hour market window across the whole village.

At 10 am after seven days all 539 residents in each price group were alive. At one coin, only 33 of 274 households had a member who had earned business wages. At six coins it was 65 of 274. The six-coin firms had paid 3,464 coins in wages and casual work had paid 241. In the same period we counted 7,541 personal hunger resets. These are a rough measure of meals, not a grocery bill. Starting bread, relief, sharing and changing prices all matter.

## What happened to the money

At six coins per board in Village 53, after 180 days the joinery had 25,108 coins, the bakery had 1,739, and the treasury had 2,607. Only nine residents were alive. A sale increases the firm's cash. Wages, inputs, rent and overhead spend it. Owners receive remaining cash on closure. There is no regular owner draw on retained earnings.

In a matched experiment we returned excess business cash to the treasury and left it there. Survival across the eleven villages was identical in aggregate to leaving the money with the firms. Paying households out of the treasury without returning any surplus kept everybody alive for 30 days and lost everybody by 180 at six coins. Spending enough to keep everyone fed increased sales, but the proceeds accumulated in the businesses. A temporary subsidy can hide the problem.

## A test with finite buyers

We capped purchases at ten boards per village per day. The cap takes effect just after the opening production orders, before the first sale. This creates an unexpected demand shock. For example, Village 53 made 32 boards on its first day at six coins. The buyer accepted ten. The old code counted the remaining 22 against future demand but only offered new production for sale. The joinery stopped producing while holding boards it could have sold.

The review branch now offers those boards against the next day's quota before planning production. A regression test checks that sales use the firm's own goods, consume the quota once and resume production for outstanding demand. The price comparisons below include that fix.

We tried an intentionally simple ownership rule. Each day village-owned firms on village property returned cash above opening capital as extra rent. Residents split that day's remittance equally, with indivisible coins rotating among recipients. Private firms kept their earnings. This test reads no household wealth and spends no future receipts. Distribution is automatic, with no collection costs or missed payments. Repeatedly circulating the same coin increases cumulative payments. Only external trade brings new coins into this comparison.

| Coins per board | Alive after 360 days with retained earnings | Alive with equal remittances | Survivors short of the loaf price with remittances |
|---:|---:|---:|---:|
| 2 | 53 | 53 | 27 |
| 3 | 53 | 327 | 262 |
| 4 | 53 | 539 | 372 |
| 5 | 53 | 539 | 120 |
| 6 | 53 | 539 | 21 |

Each column covers the same 539 starting residents per price. The last column compares wallet cash with the posted price at 10 am, before the next distribution. Someone may have bread at home. The four-coin case looks fragile even with everyone alive. At two coins, even the dividend experiment had everyone alive after 30 days and only 53 after 360 days.

## What to build next

1. Give each business an explicit owner and a rule for retaining working capital and paying out realized surplus. The code already records ownership. Village receipts need a spending purpose, and private receipts should reach the actual owner. Never promise payment out of expected trade.
2. Test a voluntary household purse at home with family membership, a personal reserve and a clear inheritance rule. A household should have a way to spend yesterday's earnings while the earner is at work. An outsider should learn nothing about the purse.
3. Test households without wage earners separately. Compare genuinely demanded local work, owner spending and local relief against the equal-payment diagnostic. Keep fixed positions. Doubling potential workstations after opening only raised survivors at six coins from 100 to 151 after 180 days. At one coin the count stayed at 39.
4. Stress the result with shorter order books, loss of an owner and extended periods without exports. Do not choose a price or a universal payment because it produces zero deaths. Look for sustainable balances, household reserves and decisions a player can understand.

## Reproduce the comparison

Run `python3 research/industry/check.py` from the repository root. The check reruns 341 deterministic trajectories including repeated controls, verifies the CSVs and checks the baseline against the earlier [industry replay](replay.csv). Eleven seeds are a diagnostic sample, not a population estimate. No payout or purse experiment runs in the game.

- [Circulation](circulation.csv) contains 198 runs. Base keeps existing rules. Capacity doubles each size's position limit after initial hiring. Family evenly pools personal cash daily among living relatives, including those away from home, as a deliberately artificial comparison. Treasury tops up each living resident to two coins daily from available treasury cash. Hold collects extra rent without distributing it. Rent combines collection and top-ups. Capped does the same with a ten-board quota. Dividend divides remittances equally. Ten, Twenty and Thirty apply that distribution under the corresponding quotas. Apart from the quotas, the buyer accepts unlimited boards.
- [Price sweep](prices.csv) adds 99 runs with a ten-board limit. TenWithoutPayout keeps earnings in firms. Ten at six coins is in circulation.csv. Day zero is the first 10 am. Entries are cumulative except for balances, living counts and household snapshots. Position and staff samples are sums of daily counts. Wages exclude casual pay. Household wage coverage includes any surviving member with business wages to date. Death columns classify pre-turn conditions, with deaths outside the victim's turn in the residual. They do not establish causes.
- [Home purses](purses.csv) covers 44 runs with and without the home experiment. Actor numbers 32 and 2 identify Edith and William in Village 53. Overlap counts are pre-turn snapshots for that village only. Household membership is fixed for the test. Money may remain inaccessible after a household dies. All transfers preserve cash including purse balances.
