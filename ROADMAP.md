# From M40 to a functioning village

**Current direction after [M62](docs/earnings.md)** · [One village in a living world](ECONOMY.md) covers the agreed research scope, proposed M63 accounting work and criteria for regional trade. The earlier proposals below remain for context.

[M61 · Finding help](docs/delegation.md)

[M60 outcome and remaining problems](docs/community.md) · [M51–M60 decisions](docs/design.md)
[M50 implementation and remaining gaps](docs/society.md). The original proposal follows. The numbers below are planning labels. Revisit the order after each playable test.

**Can the village carry on after Thomas dies?** If the carpenter is murdered, who cares for his dependants, who owns his tools, who pays William, who investigates, and who repairs the mill next week? A player should be able to discover the answers by living there. Different villages should have good reasons to reach different outcomes.

## What we have learned

- [William lost access to work](docs/crisis.md). Alternative wages helped him eat, but nobody cleared the workshop. A personality cutoff sent half the surviving employees in that experiment straight into farming.
- [Knowing who has bread matters](docs/shortage.md). Public distribution produced 432 successful thefts and 6,180 failed attempts. Seeing somebody eat can leave a misleading impression of what they still own.
- [Consequences can hurt people](docs/justice.md). The Hall received 2,935 statements in 100 villages. With the new rules, 28 fewer nonfatal attacks occurred and 50 more people missed every meal. Multiple rules changed together. We still need to learn which decisions caused those differences.

## Proposed milestones

### M41–M43 · People who depend on one another

| Milestone | Missing behaviour | How we will test it |
|---|---|---|
| M41 · Anticipated consequences | Estimate the risks of losing work, trust or future help before stealing or threatening. Use witnessed behaviour to estimate who might report. Reconsider stale food leads after failure. | Replay the same decision alone, near a stranger and near a known employer. Change an unseen inventory separately. It must affect settlement only. Show the reason for going ahead or backing down. |
| M42 · Households | Distinguish kin, dependants, lodgers and unrelated housemates. Give people claims on shared stores, private possessions and responsibilities for others. | Take away a wage earner. Trace who provides the next meal, who goes without and who believes they owe a debt. Compare a lodger with a dependent under the same roof. |
| M43 · Agreements | Let people ask for help, offer paid work, borrow and promise repayment. Track acceptance, deadlines, competing obligations and broken promises. | The player can lend William a tool or decline. Leave for two days. Find out who used it, whether it came back and how that affects a second request. |

**Playable checkpoint:** Learn about a household’s problem through conversation, make one commitment, then see the result in the village without opening F3. NPCs must be able to make the same agreement without the player.

### M44–M46 · A village that can feed and repair itself

| Milestone | Missing behaviour | How we will test it |
|---|---|---|
| M44 · Ownership and access | Establish who can enter a workplace, take stock, lend tools or sell output. Distinguish physical possession from permission. | Replay one tool transfer as a loan, an unauthorized taking and a return. Check that only informed people react and that the tool exists once. |
| M45 · Production and exchange | Connect grain, milling, flour, fuel, baking, transport and sale. Account for wages, customers, imports, losses and reserves. | Disable the mill and watch existing flour run down. Restore access or arrange imports. Every new loaf and payment must have a source. |
| M46 · Recovery and succession | Allow safe scene clearance, burial, estate claims, temporary cover, hiring and training. Replace automatic career switches with decisions based on means and knowledge. | Kill Thomas or remove the miller. Track who can authorize reopening, who inherits, who takes the work and how long shortages last. Explain a lasting closure if nobody qualifies. |

**Playable checkpoint:** The player can earn a wage, buy food, deliver supplies or help reopen the workshop. Run a second version without intervention and compare the effects on named households.

### M47–M49 · Authority, unequal power and collective action

| Milestone | Missing behaviour | How we will test it |
|---|---|---|
| M47 · People with authority | Assign responsibility for public stores, dues, safety and disputes. Give officeholders limited time, funds, information and successors. | A steward cannot release more grain than the store contains. Remove the steward and trace who may act next. Compare access for a wealthy household and a poor one. |
| M48 · Justice and restitution | Review evidence, hear conflicting testimony, decline weak cases, order restitution and decide whether enforcement is worth the risk. | Compare one rumour repeated five times with independent witnesses. Follow an accused player through a hearing. A payment must leave one purse and reach another. |
| M49 · Responses to crisis | Let households and officials organize relief, negotiate purchases, hoard, migrate or refuse demands. Track who bears the cost. | Repeat the famine with finite household stores and three paths to resupply. Compare who eats first, who pays, who leaves and whether assistance continues after the official changes. |

**Playable checkpoint:** The player can testify, seek restitution or help move grain. An official may refuse. The player should be able to learn why and pursue another course.

### M50 · Does the village hold together?

Run the same playable rules headlessly and in Godot. Begin with 100 matched villages over 90 days. Extend selected ordinary and failing villages to a year. These are proposed test horizons, not claims about current performance.

| Test | Evidence needed to call it functional |
|---|---|
| Ordinary life without a player | Track food, wages, sleep, work, social time, health and open obligations by household. Investigate persistent deprivation, repetitive actions and unexplained population loss. |
| A recoverable shock | Repeat a murder, a mill closure, a failed harvest and an absent official. Trace how essential work resumes or identify the actual constraint preventing recovery. |
| A genuine catastrophe | Remove all food and prevent resupply. Check that relief cannot invent resources. A well-explained collapse is a valid outcome. |
| Persistence and agency | Save during a dispute, reload and replay identical inputs. Compare with uninterrupted play. Then change one player action and trace who learned about it and what changed. |
| Human comprehension | Ask a player to explain what happened to Thomas’s household, who now runs the workshop and what they could do next. Compare their explanation with the event history. |

## How to judge every milestone

1. Use deterministic Rust checks for impossible events, duplicate possessions, unauthorized knowledge and stalled routines. Model critical contracts before implementing them. Preserve the smallest failing example.
2. Publish the distribution of results, the worst cases and a readable account from one person’s perspective in the Observatory. Check unusually repetitive, surprising and apparently successful cases against the underlying events. Use language-model review to propose hypotheses for executable tests.
3. Compare matched villages with one change at a time. Measure both the intended benefit and costs to other people. A lower crime count alone could mean fewer witnesses, fewer opportunities or fewer survivors.
4. Add visible feedback and an individual player action in Godot as each system lands. Keep private beliefs in the debug inspector. Ordinary play uses conversations, visible events and the player’s journal.

The first target is one settlement over a difficult year. Full generational succession, regional politics and multiple simulated settlements can follow. The design still needs a specific historical setting before we settle inheritance customs, land tenure and legal powers.
