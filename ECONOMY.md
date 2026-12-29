# One village in a living world

[Batch 1 · M64–M70 experiments and limitations](docs/productive.md) · [M63 trade boundary](docs/boundary.md)

**Decision after [M62](docs/earnings.md)** · Develop and validate one village first. Keep the existing outside buyers and resource assumptions as a reproducible control. Vary what can enter and leave the village in experiments. Move to an abstract external market only after the [readiness review](#readiness-review). Multiple simulated settlements come later.

**Experimental batch** · [Results and unresolved failures](docs/bread.md) · [Batch 1.1 — Household earnings, wage offers and recovery expectations](EMPLOYMENT.md). Focus on bread and its existing supply chain. Defer other products and independent businesses until we review household access, wages and the bread accounts and agree to expand.

[Village research](#eight-questions-for-one-village) · [Experiments](#experiment-matrix) · [World architecture](#how-the-world-could-scale) · [Sequence](#development-sequence) · [Earlier roadmap](ROADMAP.md)

## What the player should experience

Imagine the player kills a carpenter. While the workshop is closed, a merchant may find another supplier. A rival workshop could hire extra hands. Higher timber demand might lead a lord to restrict woodland access, leaving families short of firewood. Or a neighbour might reopen the original workshop before the merchant leaves.

Each link needs a person with a reason to act, the means to do it and a way to learn what happened. The player should be able to follow the consequences through a conversation, a changed price, an idle bench or a journal entry. The engine must also allow the disruption to end locally.

Keep the player in the role of one inhabitant throughout development. Pair each new system with a small action in Godot and a visible consequence when one occurs. Reserve private beliefs, alternative histories and village-wide accounts for research tools.

## What M62 can tell us

In village 53, Matilda started with 30 coins. She shared one plane with twelve other carpenters. By day 30 she had missed 62 attempts to work and her savings were gone. Making the plane available in a copy of the world let her start her first missed shift. Whether an investment in another plane would pay for itself is a different question.

| Current assumption | What it hides |
|---|---|
| [Outside buyers](src/lib.rs#L1059-L1080) pay one coin per unit. They take at least one unit per completed shift, or the overflow above ten units per inhabitant if larger. | Buyers have no budget, destination, freight limit or reason to stop buying. Sales cannot establish commercial viability. |
| In a 90-day ordinary replay of village 53, external buyers took all 1,676 boards and 39,790 of 48,286 loaves. All twelve market stocks began and ended at 500. | Full shelves can conceal dependence on outside receipts and residents who cannot afford food. This is one illustrative run. |
| The shared treasury funds wages. Employers can receive a share without financing the payroll. Local prices follow stock thresholds. | Profits, insolvency and the relative appeal of trades cannot yet be inferred from sales. |
| Farmers and foresters can keep producing without depleting land or trees. Boards consume no timber. [Milling and baking](src/society.rs#L458-L479) require grain, flour and wood once society is enabled. | Labour and equipment constrain output, but natural scarcity and competing uses of timber are incomplete. The [opening history](src/tasks.rs#L105-L123) runs under different rules. |
| [Retraining](src/society.rs#L540-L560) directs selected residents to essential trades. [Emergency imports](src/society.rs#L746-L770) can supply relief bread under limited conditions. | Residents cannot freely specialize in carpentry or routinely import everything the village stops making. |

Keep three levers distinct. **Local production** draws on local resources. **External supply** determines what outsiders offer to sell. **External demand** determines what they will buy. An inexhaustible forest does not imply free imported timber. An unlimited buyer does not imply a supply of food.

<a id="m63"></a>
## M63 — Economic boundaries and accounting

Preserve the ordinary M62 run as a named control. Start with observation. Introduce experimental changes behind explicit scenario settings. Keep the shared wage payer and existing gameplay in the control.

1. **Inventory the opening.** Identify the owner, custodian and location of each balance, store, tool and shipment. Mark unresolved ownership explicitly. Separate initial endowments, warmup, staging and play so opening wealth has a history.
2. **Trace transactions.** Record time, actor, payer, recipient, authorizing rule or agreement, commodity, quantity, price, origin, destination and cause. Distinguish the person who acted from the beneficiary. Record theft as an unauthorized transfer. Account for gifts, loans, repayments, taxes, relief, wear, destruction and unpaid obligations as well as sales.
3. **Reconcile independently.** For each good, closing quantity equals opening quantity plus production and imports less inputs, consumption, losses and exports. Count stock in transit once. For money, internal transfers cancel across all wallets, businesses and public funds. Reconcile net external payments and explicitly declared creation or removal. Track outstanding debt separately from cash. Report the first unexplained difference.
4. **Make the boundary configurable by good and direction.** Offer zero, finite or unlimited amounts independently, with explicit prices, replenishment periods and start or stop times. Specify what happens to rejected goods when storage fills. A refused sale cannot generate revenue or silently delete stock. Keep unfilled offers separate from completed exchanges.
5. **Keep ordinary decisions local.** A trader can see an offer through a visit, a message or an agreement. Researchers can inspect the full ledger. Simulated residents cannot query it. Keep in-memory history bounded, expose truncation and stream longer audit records outside the world.
6. **Verify and publish.** Replay identical seeds with observation on and off. Compare decisions, balances and serialized world state, including save and restore. Exercise zero demand, exhausted supply, partial fills, simultaneous claims and replenishment. Check for duplicate payments after reload. Update the relevant formal models before changing contracts. Publish runnable comparisons, raw records, one resident’s story and unresolved discrepancies in the Observatory.

A first trade test could allow unlimited timber imports at two coins, unlimited board exports at four, 200 grain imports per week, 20 iron imports per month and zero bread exports. These are illustrative settings. Record which side pays each price. M63 can use a test counterparty without building a neighbouring town.

## Eight questions for one village

| Research area | What we need to represent | Trial and evidence |
|---|---|---|
| Individual livelihoods | Skills, job search, wages, saving, borrowing, learning and changing trades | Give Matilda enough money for a plane. Compare her choices with the same day without the gift. Check what she knew, what else she needed and whether she could earn more. |
| Households | Shared meals and assets, domestic work, care, gardens, dependants and obligations | Remove the main earner. Follow who takes on work and care, what gets sold, who offers help and which needs go unmet. |
| Businesses | Separate ownership, inventory, cash, employees, orders, debts and succession | Give one carpenter better equipment and another trusted customers. Follow competition, cooperation, unpaid wages, hiring and closure over a year. |
| Production and specialization | Recipes with inputs, outputs, duration, equipment, wear, skills, workplace and substitutes | Introduce pottery using clay, fuel, kilns and demand. Count changes outside definitions. Can someone enter the trade without a dedicated pottery decision branch? |
| Markets and prices | Customary prices, posted offers, bargaining, bids, contracts, barter, gifts and rationing | Double the export price of boards, then restore it. Track who hears first, who invests, who is displaced and what remains unsold. |
| Institutions and collective action | Shared facilities, maintenance, welfare, contributions, enforcement, appeals and mutual aid | Break a well. Follow who notices, organizes, pays, supplies labour or declines. The well may remain broken. |
| Power and inequality | Control of land, credit, tools and market entry, privilege, coercion and resistance | Give one resident title to every plane. Observe rents, collective purchases, refusal, theft, petitions and departures as those options become available. |
| Continuity across generations | Births, aging, marriage, education, migration, inheritance and institutional succession | Let the only smith die. Trace ownership, dependants, skills and supply separately. Can a successor work, can residents import tools, or does the forge close? |

## Experiment matrix

Use the same initial villages and change one condition at a time before combining shocks. Unlimited offers still require payment, access and time. Keep the historical control separate from the abundance experiment.

| Trial | Outside suppliers | Outside buyers | Question |
|---|---|---|---|
| Abundance | Unlimited | Unlimited | Which constraints remain inside the village? |
| Self-sufficiency | None from the start | None from the start | Can local production support residents? |
| Export specialization | Limited | Unlimited | Do workers crowd into one industry or exhaust inputs? |
| Import dependence | Unlimited | Limited | Who can pay for necessities? |
| Sudden isolation | Stop after trading | Stop after trading | How long do stocks and savings last? |
| Construction boom | Unchanged | Temporary board orders | Does investment survive the end of the boom? |
| Trade collapse | Unchanged | Orders fall sharply | Who bears unsold stock and missed payroll? |
| Food shortage | Restrict food | Unchanged | Who can still obtain a meal and through whom? |
| Import price shock | Raise prices | Unchanged | Who substitutes, cuts consumption or borrows? |
| Monopoly | One supplier | Unchanged | Who gains bargaining power and who challenges it? |

Run local resource depletion separately from trade restrictions. For example, compare a finite woodland with and without imported timber. Test whether the duration of plane use explains lost work before attributing hardship to ownership. Compare an extra plane, shorter reservations and alternative paid work. Measure displaced work elsewhere.

### How to judge a run

- **Hard failures** include unexplained money or material, duplicate claims on labour or equipment, impossible ownership transitions, unauthorized access to private information and payments without funds or explicit credit. Minimize each failure into a replayable regression.
- **Investigate** repeated failed attempts, long unemployment, idle tools during shortages, perpetual losses, unused reachable food and persistent exploitation. A surprising action warrants inspecting alternatives and beliefs before changing the rules.
- **Describe outcomes** through consumption, health, wealth distribution, mobility, occupational mix, business entry and exit, household resilience, trust, crime, political concentration and cooperation. Poverty, failed coordination and collapse can be credible outcomes.

Publish denominators, affected people and villages, outliers, paired differences and costs to bystanders. Distinguish hourly observations from episodes and observations from causal tests. Run a difficult year first, then multi-year cohorts. Include passive controls and individual player interventions. Preserve seeds, rule versions, boundary settings and reproduction commands. Use narrative review to generate hypotheses and executable tests to check them.

## How the world could scale

**Preferred direction for exploration** · Keep households and businesses independent, connect markets through geography, and vary simulation detail when measurements justify it. Use settlement totals for accounting and performance. Leave individual decisions with the actors who have the rights, information and means to make them.

| Option | Useful for | Risk to test |
|---|---|---|
| A. Simulate every actor and exchange | Precise personal consequences, private deals and corruption | Cost, initialization and cascading errors at scale |
| B. Aggregate economies by settlement | Cheap comparisons of surplus, shortages and regional specialization | A single village decision can erase disagreement, illicit trade and local ignorance |
| C. Independent actors using shared markets | Competing firms, direct contracts, merchant careers and player participation | Finding partners, enforcing agreements and moving goods need credible rules |
| D. Trade networks shaped by geography | Ports, roads, rivers, weather, tariffs, danger and changing centres of commerce | Administrative neighbours may be poor trading partners |
| E. Multiple levels of detail | Distant production cycles, shipments, household consumption and institutional decisions | Switching detail can invent inventory, erase obligations or rewrite history |

A settlement describes a place. A jurisdiction defines where an authority claims power. A market connects offers. A government owns particular assets, collects revenue and enforces particular rules. A household, workshop, guild, church or lord can have interests spanning several places. Peter can live in one village, own timber rights in another, owe a city lender money and sell directly to a foreign buyer.

Keep **physical possibility, legal permission, social acceptance and personal willingness** separate. If a lord bans grain exports, Peter may still own a cart and grain. Does he know the ban? Who can see him leave? Will a witness report him? Will anyone enforce the rule? A prohibition should support compliance, evasion and contested authority.

The same exchange should work with a test buyer, a town with a finite budget, a travelling merchant or a player business. Represent offers, acceptance, delivery and settlement separately where time or risk intervenes. Keep title, custody, payment and knowledge distinct. Carry identities, balances, obligations, goods in transit and causal history across changes in simulation detail. Returning to a distant workshop should reveal a credible account of who made its boards and where the proceeds went.

### Economic research behind the tests

Use Sen’s entitlements to examine access to food, Ostrom’s work on shared resources to study maintenance and sanctions, and Coase’s transaction costs to compare employment with direct trade. Simon and Hayek motivate limited knowledge. Search theory asks who hears about openings in time. Hart and Holmström help frame contracts and control after disruption. Arrow and Debreu motivate tracing effects across markets, while Krugman motivates testing routes and specialization. Matched interventions draw on experimental economics, including the work of Banerjee, Duflo and Kremer. These are research questions. Historical institutions, prices and customs still require a setting and evidence.

## Development sequence

| Phase | Focus | Decision |
|---|---|---|
| I | Accounting, ownership and the trade boundary | Can we explain every flow? |
| II | Skills, production, equipment and investment | Can people improve their livelihood? |
| III | Households, businesses, employment and credit | Can people organize and finance work together? |
| IV | Prices, contracts, competition and information | Can exchange coordinate activity? |
| V | Government, rights, authority and public goods | Can residents govern shared problems? |
| VI | Demography, succession and persistence | Can one settlement continue as its members change? |
| VII | Abstract external markets, transport and eventually a second village | Can distinct communities become interdependent? |
| VIII | Kingdoms, warfare, migration and cultural change | Can larger societies emerge and persist? |

Phases I–VI define the agreed single-village scope. The earlier [roadmap](ROADMAP.md) preserves the original milestone proposals. Revisit sequencing after each playable experiment. No deadlines, population targets or fixed milestone numbers beyond the M63 proposal are implied.

## Readiness review

Before replacing controlled external offers with an abstract market, document evidence for each question and record unresolved limitations.

- [ ] Can every coin and material flow be reconciled from initialization through play?
- [ ] Can a new trade use existing production and decision rules?
- [ ] Can people discover and pursue alternative livelihoods with local knowledge?
- [ ] Can independent enterprises form, hire, pay, default and close?
- [ ] Do supply and demand changes affect actual exchanges and unsold inventory?
- [ ] Can institutions influence behaviour and face challenges or evasion?
- [ ] Can residents adapt to shocks, and can we explain cases where they fail?
- [ ] Do multi-year runs preserve continuity without unexplained systemic failures?
- [ ] Can a researcher reconstruct consequences and a player discover them in the world?
- [ ] Can a finite test buyer replace the unlimited buyer without rewriting local decisions?

**First transition.** Give an abstract trading partner a finite budget, inventory, demand, replenishment cycle, transport capacity and travel time. Compare matched offers against the test buyer. Verify the same local settlement rules and explain any divergence before simulating both sides in detail.

**First two-village trial.** Give one village fertile land and little woodland, the other abundant timber and poor soil. Connect them by road. Observe whether anyone discovers a reason to trade. Break the bridge in one replay. Compare routes, shortages, prices, employment and household meals. Trade and recovery are possibilities, never required endings.
