# Could Edith spend William's wages?

In Village 53, William worked at the joinery. Edith headed their household. In the original six-coin run, William earned 58 coins in a week. Edith had none left and died by the day 14 check.

With a shared food budget, William contributed 58 coins in the first week. Edith spent 15 household coins on bread in that time. By day 180 she had spent 282 from the account and was still alive. William had contributed 1,161. Other relatives could also pay in and buy bread. We can't attribute particular loaves to William's deposits.

The family did better. The village still lost 33 of its 49 residents.

## What changed in the playable review build

* **B1 · Membership.** Living heads, kin and dependants share the account for their home. Lodgers and the visiting player have separate purses. A relative can still spend after the head dies. Leaving the household revokes access and changes the resident to a lodger. The last member takes the residual personally or into their estate. A death without an heir can still strand estate funds. Departures are an engine operation. NPCs do not yet decide to move out.
* **B2 · Contributions.** On each payment from an employer or casual market job, the worker keeps at least five coins if available. Only new earnings above that reserve can contribute. The deposit stops when the account holds three times the number of living members times the worker's last observed loaf price. The initial estimate is one coin. This is a standing payment rule. The worker does not read a live family balance to choose work. Three loaves per person may cover less than three days.
* **B3 · Food.** At checkout a member can spend family funds on bread, covering a shortfall personally. Cash cannot be withdrawn for unrelated purchases. The payment system checks both wallets and the sale before releasing funds. Household cash is accessible at the market without carrying a physical purse. Food still needs transport. A member who recently saw an empty pantry can buy a loaf on a market visit while carrying none and below 55 hunger. This opportunity expires after two days and is limited to once per day. The loaf can be eaten or stolen before it gets home. Deposits also depend on hunger and available pantry space.
* **B4 · Evidence.** [Download the 352 observations](households.csv) or inspect the [replay code](../../examples/households.rs). Each run starts with 49 NPCs and one idle player. Eleven seeds ran at two outside prices per board under four policies. Each cell below counts living NPCs at day 180. Each price column starts with 539 resident appearances. We reuse the same villages across comparisons.

| Policy | One coin | Six coins | Combined survivors | Starvation deaths | Killed |
|---|---:|---:|---:|---:|---:|
| Original individual purses | 39 | 100 | 139 | 939 | 0 |
| Target without the extra market loaf | 35 | 154 | 189 | 887 | 2 |
| **Target with provisioning** | **36** | **162** | **198** | **878** | **2** |
| Pool all new wages and casual earnings | 40 | 161 | 201 | 875 | 2 |

Pooling leaves opening cash, gifts and inheritances private. Both target runs share the same family checkout and home deposit rules. Switching off the extra purchase isolates that opportunity. Comparing the original individual rules with the target changes both financing and behaviour. Three additional pooled survivors across 1,078 appearances provide little basis to abandon personal reserves.

## Why keep this under review?

**Sharing works best where there is income to share.** At six coins the target improved survival in all eleven seeds. The villages still had just 55 employees in operating firms at the final check, the same as before. Residents bought 64,875 loaves compared with 42,941. Recorded meals rose from 44,019 to 65,936. Living households held 27,272 coins including 213 in food accounts, compared with 46,235 in the original run. The surviving firms reported 308,317 coins of cumulative profit compared with 291,034. That profit is an accounting measure and excludes firms that closed.

At one coin, only nine staffed positions remained across all eleven villages. Living households held just 28 coins combined. Nobody survived in Villages 7 and 0, where the individual runs ended with four and five survivors. Village 48 moved the other way, from zero to four. We cannot explain each reversal from the totals. Compare loss of work, spending and food access before choosing a permanent reserve.

**Two villagers died in fights in the target runs.** Alan 34 killed John 19 in Village 1 and Rose 47 killed William in Village 2, both at the lower bid. In both event histories a threat and resistance immediately preceded the killing. These are fatal blows in the existing food conflict system. The comparison cannot establish that sharing caused either fight.

**Money sometimes arrived too late to help.** In the target runs no starvation victim could afford a stocked loaf immediately before the fatal turn. In pooled runs two could. Alan 15 in Village 0 at the low bid failed to buy bread. By his next market turn the account held one coin. John 17 in Village 4 at the higher bid had one household coin while looking for work. Both asked for bread and left the market before dying. The asking rule still considers personal cash and a failed purchase can delay another attempt. Test whether a local affordability check should take precedence over asking before changing the retry rule. NPCs should never see remote deposits automatically.

## Reproduce the comparison

Run from the repository root. Earlier industry studies select individual purses explicitly. All four policies use the same scheduler and settlement code. Existing review saves without family accounts require a fresh village.

```sh
cargo run --release --locked --example households > /tmp/homes.csv
diff -u research/industry/households.csv /tmp/homes.csv
cargo run --release --locked --example ledger -- 53 6 180 32 > /tmp/edith.jsonl
```

The first command logs timings and killing contexts to stderr. One local release run took 6.1 seconds for individual purses, 8.5 without extra purchases, 8.8 for target and 9.9 for pooling per 22 villages. Concurrent build activity and more surviving residents affect these figures. They do not measure Mac frame rate.

Rows are cumulative through 10 am on days 7, 14, 30 and 180. Wealth and staffing are snapshots. Lodgers count as separate economic units. Medians use the upper middle observation. An empty population reports zero. A home unable to buy has no living member with enough personal plus accessible cash for a loaf at the current price. Stock and travel are separate constraints. Liquid wealth includes living members' personal balances and their shared cash once per home. It does not measure time since last spending. Workers counts unique payroll recipients, staff counts current contracts, draws counts coins, and packed counts extra purchases rather than deliveries. Actor 2 and actor 32 identify William and Edith in Village 53 only.

[Design decisions](../../DECISIONS.md) · [Remaining ownership, taxation and social work](ECONOMY_BATCHES.md)
