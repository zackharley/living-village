# Who gets the profits, and who can restart production?

**In Village 1, the bakery had money. Its potential replacements didn't.** In the earlier [services study](SERVICES.md), the bakery had 672 coins at the day 56 check. Hugh 4 managed it and the roster was empty. By the next check Hugh was dead and the business had closed. The village owned the bakery and received its remaining cash.

Four residents were still alive. Their personal balances were zero, zero, two and zero coins. The market advertised a bakery requiring 15 coins of capital. A private founder also had to keep three coins. Even pooling all four wallets would have left them short. The treasury had 4,171 coins and no way to invest. All four died by the final check.

In the revised run an earlier change mattered. Alan 25 died while managing a second bakery in the former workshop. That bakery stayed open until day 31 instead of closing on day 29. Staffing diverged. Peter 42 was on the original bakery's roster when Hugh died and had taken over by day 40. Four residents survived to day 180 and the market held 201 loaves. This happened even with owner payouts and public investment both disabled. The paired runs establish that neither payment was necessary for this outcome. They don't isolate every effect of succession and staffing.

## B8 · Follow the money

Each column covers the same 11 seeds, 49 NPCs per village and one idle player. The price is the outside buyer's bid for a board. Cells count survivors after 180 days out of 539 at each bid. Changing initial ownership assigns rights to already funded companies at opening. Nobody pays an acquisition price. Buildings stay village-owned.

| Initial business owners | One coin | Six coins |
|---|---:|---:|
| Earlier B7 rules | 41 | 164 |
| Village, retained earnings, no public starts | 43 | 164 |
| Village, weekly draws, no public starts | 43 | 164 |
| Village, weekly draws and limited public starts | 43 | 164 |
| Each manager owns their business | 48 | 180 |
| Each manager's household owns the business | 45 | 197 |
| Bakery manager owns both businesses | 48 | 176 |
| Village bakery, private joinery | 50 | 168 |

**At six coins, the village collected 293,561 coins in distributions without improving survival over retained earnings.** Village treasuries ended with 322,662 coins combined. In the family runs, families received 300,671 coins. At the final check 22 of the 94 surviving households had members who had received family proceeds. This still leaves most households without direct access to ownership income.

In Village 53 at the high bid, residents earned 370 coins from service work with communal ownership, 470 with individual ownership and 757 with family ownership. The same village had 16, 17 and 18 survivors respectively. Across all eleven high-bid villages, family ownership produced 8,516 coins of service earnings compared with 4,292 under communal ownership. These are matched examples of different spending patterns. They do not show that family ownership always works best. Mixed ownership had the most survivors at the lower bid.

### How a draw works

Every seventh day, after closing the books and settling due wages, a managed company can pay the smaller of two amounts.

* Cumulative realized profit less prior distributions, outstanding obligations and wages just settled against earlier work.
* Current cash less outstanding obligations and a reserve for seven days of full production at current input quotes. The reserve includes wages, materials, rent and overhead.

Negative amounts pay nothing. An investment adds cash without creating profit. A draw moves money without adding an expense. Family proceeds go through a separate account and split among living members, rotating indivisible remainders. Personal proceeds then follow normal household contribution and spending rules. The food budget cannot finance an investment.

## B9 · What happens when someone dies or a business fails?

Property ownership, tenant ownership and management are separate. The checked transfer operation uses the current title and, for a tenant, its generation. A surviving employee can take over management. Otherwise a living private owner or family representative can take over. Standing orders can continue during a short vacancy. Three consecutive failed daily reviews or inability to cover fixed bills can close a firm sooner than a successor arrives.

Family title follows a living family representative. A last member leaving takes the title personally. Private title and wage claims follow the existing household successor rule on death. Without an eligible successor the village receives the private title, coins and wage claims. These are provisional inheritance choices. They do not implement a complete estate system.

Closing businesses settle wages before paying owners. Insolvent balances are recorded as losses and cannot follow a new tenant. None of the 275 runs generated a wage write-off. The partial-payment and insolvency cases are exercised in [tests](../../src/town/tests.rs). Removing a private bakery owner at the high bid left 177 survivors compared with 180 without that intervention. That comparison also includes the forced deaths themselves.

## B10 · Can a village recover?

At the high bid we withdrew the board buyer for 14 days. We measured when workers actually made new boards after demand returned.

| Permission to use treasury capital | Villages producing boards again | Residents alive at day 180 |
|---|---:|---:|
| Private startups only | 8 of 11 | 86 |
| Private and village-funded startups | 11 of 11 | 105 |

With public investment available, the villages financed eight starts with 96 coins of capital in total. Boards resumed between the day 51 and day 72 checks. In Village 1, a public investment appeared at day 61 and output resumed by day 64. Without that option the village produced no new boards after the interruption. The high-bid scenario without an interruption had 164 survivors. **Restoring output still left a substantial human cost.**

A resident at the market can pursue a private listing first. The village can post a funded management opportunity on its own empty property for a missing trade. The published daily return must be positive, seven days of projected returns must exceed conversion cost and the total startup cost must fit within a tenth of treasury cash. An available applicant must be present, healthy enough and free of a current employment contract or management role. The village checks funds and vacancy again, retains ownership and waits 30 days before another investment. No worker, customer or sale is guaranteed.

Two results need investigation.

* **Repeated failures.** With permanent loss of board demand, 43 residents survived across the 11 high-bid villages. There were 70 private starts and 81 closures. In Village 44 Thomas opened a bakery in the former joinery by day 32 and was managing another generation of that bakery by day 35. [Issue 7](https://github.com/zackharley/living-village/issues/7) tracks whether public estimates and memory of earlier losses support those decisions.
* **Depleted reserves.** At one coin the three-day reserve left 44 survivors but only four operating firms across eleven villages. The seven-day and fourteen-day policies each left 43 survivors and eleven firms. In Village 1 a replacement bakery opened by day 160 and was vacant again by day 162. [Issue 8](https://github.com/zackharley/living-village/issues/8) tracks whether startup capital lasts long enough. A survivor count can hide a business collapse.

## Reproduce and inspect

[All 1,100 snapshots](ownership.csv) · [Replay source](../../examples/ownership.rs) · [Ownership rules](../../src/town/ownership.rs) · [Village 1 investigation](https://github.com/zackharley/living-village/issues/6)

Run from the repository root. The first command prints the full CSV. The remaining commands print changes in staffing and ownership at daily checks.

```sh
cargo run --release --locked --example ownership > /tmp/ownership.csv
cargo run --release --locked --example ownership -- 1 1 b7
cargo run --release --locked --example ownership -- 1 1 village
cargo run --release --locked --example ownership -- 1 6 shock
cargo run --release --locked --example ownership -- 44 6 permanent
```

The main comparison uses 11 configurations at both bids and three high-bid disruptions. Each run starts at midnight, with daily checks at 10 am. The CSV includes days 30, 57, 90 and 180. The disruptions start immediately after the day 29 check. Temporary demand returns immediately after day 43. The loss scenario removes the current individual owner of the original bakery if present. The permanent scenario continues without a buyer. The private-only recovery comparison uses communal opening titles and disables public starts. Short and long change only reserve length. The playable review build uses the village configuration. Earlier experimental saves need a new world. There is no new player interface or general tax system in this batch.

Daily checks reconcile each wallet, family account, treasury, relief fund, service escrow and firm against receipts. Flows accumulate after opening. Wallets include living NPCs only. Tills count current firms. Public capital excludes conversion costs. Home counts use living residents and treat lodgers separately. A home cannot buy if no living member can afford a loaf using private and food funds at the current price. Receiving homes have a living member who received a personal distribution or a family share. Visits count eligible market turns with positive listings, including repeats. A minimum of zero means no eligible quote was measured. Timing fields use -1 for unobserved events. Daily checks can miss intraday vacancies. The first new bread measure requires a sampled vacancy followed by reopening and fresh production. Last flat day records the most recent day without increased bread output. The [finite model](../../spec/OwnerDraw.tla) checks a small payout and closure example independently of the replay evidence.
