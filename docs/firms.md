# M87–M90 · When board sales compete with supper

[Explore the comparisons](https://zackharley.github.io/living-village/#firms) · [Resident audit](../results/m90/audit.csv) · [Accounts](../results/m90/firms.csv)

In Village 7, the carpenter can usually make two boards from one piece of timber. A merchant pays a coin for each exported board. Two coins cover the carpenter’s wage. Nothing remains for wood. With its own till and the ability to turn down a loss, the workshop bought no timber in 60 days.

We raised the merchant’s offer to six coins per board. The workshop made 1,266 boards. It started with 600 coins, collected 7,596, spent 1,306 on timber and paid 1,286 in wages. It finished with 5,604 coins.

The bakery also buys wood. Its spending on wood and flour rose from 1,404 to 4,225 coins. The market had no bread at 230 of 1,440 hourly checks, up from zero. The 49 residents ate 5,492 meals, down from 5,880. All survived. We changed the outside offer alone, which also affected jobs, purchases and production. The experiment doesn't isolate the effect of each subsequent decision.

## M87 · What happened to workers under the old rules?

We observed every scheduled turn for ten 49-person villages under three earlier rule sets with woodland replenishment of five units per day. The audit sets a flag after ten refusals or delays in 60 days. A flag calls for investigation. It doesn't establish that a villager could have known better.

- Under M80, 489 of 490 residents received at least ten refusals. Thomas in Village 9 received 162. The bakery in Village 7 still held 3,524 coins after all 49 residents died. Available money could not guarantee either work or food.
- M81 enabled market notices before workers left for a shift. Refusals fell from 33,059 to 917, nobody reached ten, and deaths fell from 298 to 42. The change prevented trips to unavailable jobs. It also changed subsequent labour allocation. We cannot attribute individual deaths to travel time alone.
- Under the complete M86 rules (stage 85), 55 people encountered 8,372 workshop delays. Of those people, 54 had at least ten delays, 53 later completed practice in the bread chain and 22 held a different primary job at some point. Those groups overlap. Practice includes unpaid failures. Thomas in Village 44 encountered 277 delays and tried another trade while retaining his primary job.
- There were 175 turns ending with a hungry resident who lacked bread and couldn't afford a loaf. At those snapshots no awake, nearby household member could cover the gap while retaining the required two-loaf cash buffer. The eight coins of help recorded during the runs had already changed the recipients’ circumstances. This narrow opportunity for assistance helps explain the low transfer count. It says little about relatives who could have planned ahead.
- Every M86 bakery had more cash at day 60 than at day 30. Export receipts and the absence of distributions or major reinvestment let cash accumulate. Two observations cannot establish indefinite growth.

The counters do not yet compare foregone offers or evaluate the profitability of individual lessons. Those require evidence about worker knowledge and instructional time.

## M88–M90 · What changes when businesses pay their own bills?

Each row totals ten matched 60-day worlds with 490 residents. All survived each comparison. An empty check is one hourly sample with zero market bread. Stock can run out between checks. The ordinary opening replenishes 20 wood per day. All other rows use five.

| Rules | Boards | Loaves baked | Meals | Empty checks | Workshop cash at end |
|---|---:|---:|---:|---:|---:|
| M86 control |15,957|84,183|58,798|0|Shared funds|
| M88 Separate accounts, pay asking price |11,308|86,060|58,798|0|20|
| M89 Competing bids |0|60,221|58,680|0|6,000|
| M90 Bids and reserves |0|60,221|58,680|0|6,000|
| M90 Ordinary forest |0|60,473|58,627|0|6,000|
| M90 Pay asking price with reserves |11,289|86,804|58,798|0|40|
| M90 Six coins per exported board |13,671|57,533|56,854|1,514|60,747|
| Same offer, unfunded workshops |0|60,221|58,680|0|0|
| Same opening, 100 public coins each on day 11 |9,156|59,822|58,527|247|36,432|

At one coin with bidding enabled, 47,080 workshop attempts were rejected despite the workshops keeping their money. This counts attempts when timber was present and the workshop couldn't make a qualifying bid. Repeated retries are a serious issue for M91. A profitable six-coin offer restored production but caused at least one empty check in every village. Six coins is an experimental price, not a recommendation.

**Failure and recovery.** When required to pay asking prices with reserves, all ten workshops depleted their operating funds and became insolvent. With competitive bidding at the original price they stayed solvent by refusing work. Unfunded workshops facing high board prices remained insolvent without intervention. The explicit day 11 injections transferred 1,000 coins in total from existing public balances. All ten reopened. Village 7 produced 1,042 boards after the rescue and recorded 13 empty checks.

## Rules and limits

Both workplaces use one ledger type for contributions, sales, materials and wages. The market holds finished goods. The bakery holds its delivered flour and fuel and reserves materials and pay for active temporary shifts. The workshop purchases timber as it works. Existing professions, apprenticeship records and tool permissions still control access. The village owns both businesses in these trials. A workshop can also be founded by an individual or a family head using their purse. There is no pooled family wallet, managerial bargaining or automatic bailout.

The first living professional holds the manager role. A daily review can appoint a successor after death. Bids use public stock and merchant terms, available cash and the office’s most recent productive day. The existing recall function keeps those figures clear for one day, reduces their influence through day four and then forgets them. The office uses a standard batch size, observed receipts and wage cost per unit, and the current flour quote for baking. It assumes local sales when displayed stock falls below the population. These are estimates. Receipts may include older stock. A role can continue to place standing orders without a named manager.

Each business caps its wood offer at estimated receipts less labour and other inputs, limited by uncommitted cash. Below ten wood, the higher qualifying bid wins and pays the larger of the asking price and rival bid. Ties follow scheduled order. A full bakery store withdraws its bid. At ten or more, each buyer can trade at the asking price within its ceiling. This is a simplified rule with instantaneous public quotes and no order queue. Outside buyers still accept unlimited exports. Prices and external demand need separate calibration.

M90 protects two coins from new commitments. Daily reviews compare cash with the reserve, a two-coin wage and the minimum cost of any missing inputs at one coin each. A shortfall pauses new work. A second failed review with no outstanding shift makes the business insolvent. Sales or authorized funding can reopen it at review. A business with enough nominal cash can still be unable to afford today's price.

## Reproduction

Run `cargo run --release --locked --example firm_audit` for the 30 historical replays and `cargo run --release --locked --example firms` for 90 comparisons. The latter checks cash, twelve goods and both ledgers daily. Product 0 is bread and 1 is boards. World totals repeat across the two ledger rows. Use only product 0 when counting meals. The Observatory compares regenerated files byte for byte and checks the control against M86. The bounded Enterprise model checks conservation and protection of commitments in a four-coin abstraction. It omits market behaviour, time and starvation.
