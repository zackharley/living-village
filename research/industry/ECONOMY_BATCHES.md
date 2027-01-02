# Following a coin through the village

[Industry review](README.md) · [William and Edith](CIRCULATION.md) · [Engine](../../src/economy.rs) · [Design decisions](../../DECISIONS.md)

In Village 53 the joinery paid William 58 coins in the first week at the higher board price. Edith shared his home and had no coins. She eventually starved while bread was available. To explain this we need to know who received the money, who could spend it and what each person knew. Those are three separate questions.

## A · Who paid whom? Implemented on the review branch

Run from the repository root. The arguments select the village seed, outside bid per board, days and optional resident ID. Omit the ID to see everyone.

```sh
cargo run --release --locked --example ledger -- 53 6 180 2 > william.jsonl
head -1 william.jsonl
```

William's first receipt shows the joinery agreed to pay him two coins at 08:10. At 10:10 he finished work and received both coins. The remaining balance was zero. Over 180 days the stream recorded 717 wage payments to William worth 1,434 coins. These are gross wages. They tell us nothing by themselves about how much Edith could spend.

The example starts after world setup. It follows every receipt even when printing one resident. At each day boundary it compares each resident, business, treasury and relief fund cash balance to opening cash plus transfers. The outside market has no simulated purse. The example fails on missing receipts or a cash discrepancy. It does not audit production or consumption. The 22 runs at bids one and six across the eleven review seeds balanced for 180 days. This checks the accounting. The [mortality problem](README.md) remains open.

### Rules to preserve

* A transaction records an actual transfer. A bread purchase checks both stock and payment before moving either. Player and NPC purchases use the same checkout. Gifts, pantry transfers, help, inheritance, business funding, purchases of inputs, imports, exports, relief and dues can all move value without a continuing contract.
* A contract identifies the two parties, when they agreed and the specific terms. Work, leases and borrowing define their own amounts and timing. A loan transfers value now and creates a separate obligation for repayment. Rent follows the existing business review and closure rules.
* An obligation records what remains due. Work locks the wage when authorized. Interrupted work earns nothing. Completed work creates a claim. A cash shortage leaves the unpaid balance for a later daily review. A replacement business in the same building has a different identity. It owes none of the prior tenant's wages. The B9 closure rule records any unpaid balance as a worker loss after available cash runs out.
* The ledger uses existing balances. Saves retain open claims separately from the latest 64 receipts and a count of older receipts. Earlier review saves without a ledger require a fresh world. Archived experiments keep their original initial conditions. Diagnostic transfers in experimental harnesses are outside the live audit.
* The [finite model](../../spec/Settlement.tla) checks a small purchase and wage example. [Ledger tests](../../src/economy.rs), [business tests](../../src/town/tests.rs) and [loan tests](../../src/society.rs) exercise the implementation. No new decision rule gives an NPC access to the ledger.

## B · Who can spend the proceeds? Household milestones implemented

[B1–B4 household results and remaining questions](HOUSEHOLDS.md) cover item 1. [B8–B10 ownership and recovery](OWNERSHIP.md) cover item 2 and limited public investment. Taxes and general treasury spending remain future work.

1. **Households (implemented on review branch).** Define membership, contributions, withdrawals and departure or death. Use the existing household identity. Compare separate purses with the [home purse experiment](CIRCULATION.md). Show what Edith could draw, what William retained and whether any other family member lost access to bread.
2. **Owners.** Identify the owner of each business. Calculate realized revenue less inputs, wages, rent and other costs. Reserve operating cash and unpaid obligations before distributing any profit. Record the payout separately from expenses. Test profitable firms short of cash, losses, closure and a new tenant. Retain fixed staffing without shifts.
3. **Taxes.** Add specialized terms for the taxable base, rate, rounding, frequency and effective dates. Distinguish the authority imposing the rule from the account receiving payment. Start with the village treasury. A future estate or player lord should be selectable without rewriting settlement. Assess once per period, credit existing payments and avoid charging twice for existing dues.
4. **Spending.** Give the treasury a funded use for receipts such as buying bread for relief. Compare holding cash, purchases and a temporary surplus distribution with a reserve and an explicit end date. Keep the distribution experimental. Record who pays and who benefits.

**Review gate.** Replay both bids with the same seeds, idle player and horizon. Publish balances by holder, household purchasing power, unpaid wages, firm survival and deaths alongside named cases. Reconcile every day. Investigate large changes and record which outcomes we accept and why. Avoid changing outside demand or introducing another industry in the same comparison.

## C · What does a broken promise change? After B

1. **Knowledge.** Let each party learn terms, delivery, payment or a missed deadline from direct experience or credible reports. Keep the actual claim intact when memory fades. A third party needs evidence. A worker can know wages are missing without knowing the employer's cash balance.
2. **Pressure.** Compare a short delay, a long delay and repeated misses. Increase urgency with hardship and the unpaid share. Cap the effect and space out reminders. A retry must never create an extra debt or punish the same missed deadline every tick.
3. **Relationships.** Build on the existing loan reactions in [society](../../src/society.rs). Track reliability separately from affection and resentment. Test a trusted friend paying late, a stranger repeatedly defaulting and a partial payment followed by full settlement. Replace overlapping loan penalties to avoid double counting.
4. **Choices.** Allow a request for payment, an agreed extension, refusal of future work or credit, and escalation through the existing justice process when evidence warrants it. Keep immediate cash sales possible. Distinguish goods merely offered from an accepted order with an agreed delivery or collection date. Record who failed to perform.
5. **Recovery.** End collection attempts after settlement. Let memories and relationships recover on their own timescales. Defer bankruptcy, comprehensive legal codes and feudal government.

**Review gate.** Replay the same agreement with on-time payment, delay, partial payment, renegotiation and default. Show the claim, evidence available to each person and the next action side by side. Test an uninformed bystander, forgotten information, save and reload, bounded retries and unchanged decisions when only hidden balances differ.

## Revised sequence after household budgets

[B5–B7](SERVICES.md) implement network measurement, abstract spending and prepaid local jobs on the review branch. The remaining sequence supersedes the earlier ordering above.

* [B8](OWNERSHIP.md) separates property ownership, firm ownership and management. Compare realized earnings with free cash after liabilities and operating reserves before paying owners.
* B9 handles succession, ownership transfers and closure. See the closure and succession tests for issues 4 and 5.
* B10 tests resilience under closures, reopening and changes in export demand. See the Village 1 replay for issue 6 and the unresolved investment cases in issues 7 and 8.
* B11 introduces tax contracts and treasury spending as separate transfers.
* B12 audits long-run stability across policies. Retain matched controls and household stories. Batch C remains the social consequences work.
