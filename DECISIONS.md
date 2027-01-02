# Game design decisions

A decision is protected by an executable example. Include the motivation beside the test and name the decision maker when known. Change a protected rule only after the underlying decision changes. Record experiments separately from adopted rules.

## Staffing without shifts

Zach chose one employee per funded position. A vacant bench can mean its employee is eating, travelling or absent. Filling it with another employee creates the scheduling problem we want to avoid. Work still takes time, businesses have opening hours and a real departure permits hiring. Introducing shifts, including alternating days, requires an explicit design change.

Run `cargo test --release --lib no_shift_scheduling`. The test probes opening and last batch times across seven weekdays with every employee away, then frees a position and checks hiring. Building capacity comes from the business premises. Three carpenters was an example, not a universal size.

## Industry definitions

Zach chose explicit businesses or external sourcing for every active industry. A prior occupation alone should never authorize production or wages. A trade can cease operating during play. The decision concerns whether the engine defines a route to production or supply, without guaranteeing stock or survival. M112 still has public fallback work. Enforcing this rule requires an economic migration and a review of income lost in that migration.

The proposed migration enforces this decision at catalog validation, ordinary job selection and production. See [the audit and release concern](research/industry/README.md). Run the tests `industry_sources_must_be_defined_before_opening` and `no_unregistered_production_and_imports_are_paid` in src/town/tests.rs.

## Purchases, promises and payment

Zach wants a buyer to exchange money for bread without a lasting agreement. A promise to pay later must remain collectible even after the original receipt leaves the history. Keep terms specific to the agreement until multiple uses justify sharing them. Settlement must never overpay, charge a new tenant or turn a private debt into public knowledge.

[Transaction and settlement tests](src/economy.rs) · [Tenant isolation](src/town/tests.rs) · [Late repayment](src/society.rs) · [Economy batches A through C](research/industry/ECONOMY_BATCHES.md)

## Household budgets and private knowledge

Zach chose personal savings alongside shared necessities. Protect the right of living family members to buy bread even when the head dies. Prevent lodgers, former members and unrelated purchases from draining the account. A market purchase must leave bread with the shopper until someone actually delivers it. A remembered empty pantry can be wrong. Reserve amounts and observation lifetimes are experiments.

[Membership and spending tests](src/finances.rs) · [Pantry observation test](src/society.rs) · [Evidence and policy comparisons](research/industry/HOUSEHOLDS.md)

## Demand-funded local commissions

Zach wants a temporary proxy for unmodelled spending that can shrink when explicit industries arrive. A resident can pay from personal surplus and a different resident can earn that money through a local task. Exclude unfunded jobs, double payment, remote discovery, spending the food budget and adding explicit demand twice. Preserve time costs and the possibility that demand disappears. These are independent orders outside permanent staffing. Rates, durations and categories are trial settings.

[Service regressions](src/services.rs) · [Network and replay evidence](research/industry/SERVICES.md)

## Owners, workers and village investment

Zach wants separate economic roles and a community capable of recovering without a guaranteed outcome. Transferring a building leaves its tenant and manager in place. Only a current owner can convey the current generation. A household representative acts for the family. The last member takes the title personally on departure. An owner's death routes private title and wage claims to the existing heir rule, with the village as the experimental fallback. Managers do not inherit merely because of their role.

Business payouts require realized earnings and cash beyond reserves and outstanding claims. Distributions are separate from operating expenses. Workers take priority over residual owner payments on closure. Unfunded claims end as recorded losses. No replacement inherits them. The treasury may publish limited funded offers for missing trades. The applicant must see and accept one at the market and the village retains title. Reserve lengths, loss treatment, succession defaults and investment limits are review policies.

[Regression cases](src/town/tests.rs) · [Policy and evidence](research/industry/OWNERSHIP.md) · [Finite payout model](spec/OwnerDraw.tla)
