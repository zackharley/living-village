# Game design decisions

A decision is protected by an executable example. Include the motivation beside the test and name the decision maker when known. Change a protected rule only after the underlying decision changes. Record experiments separately from adopted rules.

## Staffing without shifts

Zach chose one employee per funded position. A vacant bench can mean its employee is eating, travelling or absent. Filling it with another employee creates the scheduling problem we want to avoid. Work still takes time, businesses have opening hours and a real departure permits hiring. Introducing shifts, including alternating days, requires an explicit design change.

Run `cargo test --release --lib no_shift_scheduling`. The test probes opening and last batch times across seven weekdays with every employee away, then frees a position and checks hiring. Building capacity comes from the business premises. Three carpenters was an example, not a universal size.

## Industry definitions

Zach chose explicit businesses or external sourcing for every active industry. A prior occupation alone should never authorize production or wages. A trade can cease operating during play. The decision concerns whether the engine defines a route to production or supply, without guaranteeing stock or survival. M112 still has public fallback work. Enforcing this rule requires an economic migration and a review of income lost in that migration.

The proposed migration enforces this decision at catalog validation, ordinary job selection and production. See [the audit and release concern](research/industry/README.md). Run the tests `industry_sources_must_be_defined_before_opening` and `no_unregistered_production_and_imports_are_paid` in src/town/tests.rs.
