I'd make the MVP **The Living Village**. A headless simulation of a medieval village where we can experiment with emergent behaviour, causality and individual decision-making before introducing graphics.

Here's the prompt I'd use to kick off a new Codex or Claude Code project.

---

# Project: The Living Village

## 1. Vision

Build the foundational simulation engine for a highly immersive, open-world medieval sandbox RPG in Rust, using TLA+ to formally specify and verify critical system behaviours.

The long-term ambition is to create a persistent, autonomous medieval civilization that the player inhabits as an individual. The world must operate independently of the player, with complex social, economic and political outcomes emerging from interactions between simulated individuals.

The defining characteristic of this game is that the player should struggle to reverse-engineer its mechanics sufficiently to consistently metagame them.

The world should be internally consistent, causally explainable and experientially unpredictable.

The MVP will demonstrate this through a small, deeply simulated medieval village and a single disruptive event — the murder of a villager.

## 2. Project objectives

The MVP must demonstrate that:

- Individual NPCs can lead autonomous, persistent lives.
- Information propagates organically through social networks.
- NPCs possess incomplete and potentially incorrect knowledge.
- Individual decisions emerge from personality, circumstances, relationships, memories and competing motivations.
- Player actions can produce significant second-order and third-order consequences.
- Identical player actions can produce substantially different outcomes in different world states.
- The simulation can explain how and why significant outcomes occurred.
- The architecture can scale towards substantially larger populations.
- The simulation can operate independently of any graphical game engine.

## 3. Engineering philosophy

This project is intended to be developed primarily through LLM-assisted engineering.

Prioritize the following in descending order:

1. Simulation correctness and causal consistency.
2. Simulation depth and expressive capability.
3. Runtime performance and memory efficiency.
4. Determinism, reproducibility and observability.
5. Extensibility and automated verification.
6. Human readability and conventional implementation ergonomics.

Where a demonstrated tradeoff exists between implementation readability and meaningful improvements in simulation capability or performance, favour capability and performance.

Maintain machine-readable specifications, explicit contracts, architectural documentation and comprehensive verification tools that allow LLMs and developers to interrogate and modify the system safely.

Do not introduce complexity without measurable or architectural justification.

## 4. Technology stack

| Component | Technology |
|---|---|
| Simulation engine | Rust |
| Formal specifications | TLA+ |
| Model checking | TLC |
| Property-based testing | Proptest |
| Benchmarking | Criterion |
| Serialization | Evaluate appropriate Rust libraries |
| Development interface | CLI |
| Simulation inspector | Lightweight local web application |
| Future graphical client | Engine-independent integration boundary |

Evaluate Kani, Loom, Miri, Apalache and TLAPS where their use provides meaningful additional verification.

Avoid unnecessary dependencies in the simulation kernel.

The simulation must run locally without external services, network access or inference APIs.

## 5. Fundamental architecture

Design a headless, deterministic, data-oriented simulation engine.

Investigate the following architectural techniques:

- Structure of Arrays.
- Entity-component-system architecture.
- Generational entity identifiers.
- Discrete-event simulation.
- Event-driven state transitions.
- Spatial partitioning.
- Sparse relationship graphs.
- Hot and cold data separation.
- Lazy evaluation.
- Incremental computation.
- Fixed-point arithmetic.
- Deterministic pseudorandom number generation.
- Snapshotting and deterministic replay.
- Causal event graphs.
- Simulation levels of detail.
- Parallel execution of independent systems.

Select techniques based on their suitability for the workload. Do not assume every technique is necessary.

Avoid:

- Per-frame updates of inactive entities.
- Unnecessary heap allocations.
- Unbounded historical data growth.
- Global all-to-all relationship calculations.
- Nondeterministic iteration ordering.
- Hidden dependencies on wall-clock time.
- Premature coupling to a rendering engine.
- Behaviour trees or scripts that explicitly prescribe complete narrative outcomes.

## 6. Formal specification

Model the simulation as a transition system.

\[
\mathcal{M} = (S,S_0,A,T)
\]

Where:

- \(S\) represents possible world states.
- \(S_0\) represents valid initial states.
- \(A\) represents possible actions.
- \(T\) represents valid state transitions.

Establish TLA+ specifications for critical subsystems before implementing their optimized Rust equivalents.

Begin with the following specifications:

| Specification | Responsibility |
|---|---|
| `WorldKernel.tla` | World state and transition semantics |
| `Time.tla` | Temporal ordering and scheduling |
| `Identity.tla` | Entity lifecycle and identity |
| `Location.tla` | Movement and physical presence |
| `Knowledge.tla` | Observation, testimony and information propagation |
| `Mortality.tla` | Death and invalidation of future actions |
| `Ownership.tla` | Ownership, possession and transfer |
| `Inheritance.tla` | Estate distribution |
| `ActionResolution.tla` | Conflicting and simultaneous actions |

Use bounded models to explore representative state spaces.

Establish safety and liveness properties, including appropriate environmental and fairness assumptions.

### Required invariants

- Entity identities remain unique.
- Simulation time never moves backwards.
- Dead individuals cannot initiate new physical actions.
- An indivisible physical object cannot simultaneously occupy multiple locations.
- An exclusive asset cannot have multiple independent legal owners.
- Cancelled events cannot execute.
- Transactions cannot partially commit.
- Information acquisition must have valid provenance.
- Unobserved events cannot directly modify an individual's knowledge without a valid information mechanism.
- Inheritance cannot distribute the same asset multiple times.
- Decisions cannot access unauthorized objective world information.

Distinguish formally verified properties from tested properties.

Model checking a TLA+ specification does not establish the correctness of its Rust implementation. Develop an explicit conformance-testing strategy using reference implementations, generated traces, differential testing and invariant checking.

## 7. Simulation primitives

Establish a minimal set of reusable primitives.

| Primitive | Description |
|---|---|
| Entity | Persistent identity |
| State | Current properties of the world |
| Time | Temporal ordering and duration |
| Action | Attempted interaction |
| Event | Realized occurrence |
| Observation | Perceived information |
| Belief | Individual interpretation of reality |
| Goal | Desired future condition |
| Relationship | Directed association between entities |
| Resource | Something that can be possessed, consumed or transformed |

Higher-level systems should compose these primitives wherever practical.

## 8. MVP world

Generate a procedurally populated medieval village with the following default configuration.

| Property | Target |
|---|---:|
| Population | 50 |
| Households | 12–18 |
| Buildings | 20–30 |
| Occupations | 10–15 |
| Commodities | 10–20 |
| Player characters | 1 |
| Initial simulated history | 180 days |
| Simulation resolution | Event-driven |

Include:

- Residential homes.
- A tavern.
- A workshop.
- A blacksmith.
- A mill.
- Agricultural land.
- A religious building.
- A market.
- A local authority.
- Roads and paths.
- A surrounding forest.

Represent geography as a connected spatial graph with meaningful travel times.

The world must be generated from a configurable seed.

## 9. Individual simulation

Every villager must have a persistent identity and individual circumstances.

### Physical state

- Age.
- Health.
- Hunger.
- Fatigue.
- Injuries.
- Location.
- Inventory.
- Current activity.

### Personality

Model continuous personality traits such as:

- Honesty.
- Courage.
- Empathy.
- Aggression.
- Curiosity.
- Loyalty.
- Ambition.
- Greed.
- Risk tolerance.
- Sociability.
- Religious conviction.

Traits influence behaviour without absolutely determining it.

### Social state

- Family relationships.
- Household membership.
- Occupation.
- Employer.
- Wealth.
- Property.
- Debts.
- Obligations.
- Friendships.
- Rivalries.

### Emotional state

- Fear.
- Anger.
- Grief.
- Happiness.
- Stress.
- Guilt.

Emotions should change in response to experiences and decay or evolve over time.

### Cognitive state

- Memories.
- Beliefs.
- Knowledge.
- Suspicions.
- Goals.
- Plans.
- Expectations.

## 10. Relationships

Represent relationships as directed, multidimensional associations.

Each relationship may contain:

- Affection.
- Trust.
- Respect.
- Fear.
- Gratitude.
- Resentment.
- Envy.
- Familiarity.
- Obligation.
- Dependence.

Relationships must be asymmetric and evolve based on interactions and perceived events.

Avoid global reputation scores.

An individual may simultaneously love, distrust, fear and depend on another individual.

Store relationships sparsely to avoid quadratic memory consumption.

## 11. Knowledge and information propagation

Maintain a strict separation between objective world state and individual knowledge.

NPCs must make decisions using information available to them.

Support the following information mechanisms:

- Direct observation.
- Audible events.
- Physical evidence.
- Conversations.
- Testimony.
- Rumours.
- Inference.
- Deliberate deception.
- Forgetting.
- Misinterpretation.

Every significant belief should retain sufficient provenance to identify:

- What the individual believes.
- When they acquired the belief.
- How they acquired it.
- Who provided the information.
- Their confidence in it.
- Its emotional significance.
- Its relationship to underlying evidence.

Multiple individuals may hold contradictory beliefs about the same event.

Allow false beliefs to propagate independently of objective truth.

Do not implement omniscient crime detection or automatic village-wide awareness.

## 12. Decision-making

Implement autonomous decision-making using an extensible combination of utility-based AI, goal-oriented planning and bounded reasoning.

Individuals must evaluate actions based on:

- Current needs.
- Available information.
- Personality.
- Relationships.
- Emotional state.
- Expected consequences.
- Available resources.
- Risk.
- Social obligations.
- Competing goals.

Agents should exhibit bounded rationality.

They may make mistakes, underestimate risks, misunderstand circumstances, act emotionally or prioritize short-term interests over long-term outcomes.

Prevent perfect optimization and omniscience.

Decisions must produce inspectable explanations containing candidate actions, relevant considerations and the eventual selection.

Randomness may influence outcomes but must not substitute for meaningful causal modelling.

## 13. Economy and daily life

Implement a minimal functioning economy sufficient to establish meaningful interdependence.

Include:

- Employment.
- Wages.
- Production.
- Consumption.
- Food availability.
- Trade.
- Household finances.
- Property.
- Debt.
- Basic inheritance.

Villagers must follow adaptive daily routines that include working, eating, sleeping, travelling and socializing.

Routines must be interruptible by significant events.

The death or disappearance of a worker must have consequences for the surrounding economy where relevant.

Avoid implementing a comprehensive economic simulator during the MVP.

## 14. Primary experimental scenario

### The murder of Thomas

Generate a village containing a carpenter named Thomas.

Establish his relationships, household, occupation, economic obligations and social history through world generation and simulation.

Allow the player to murder Thomas inside his workshop.

The scenario must support variations in:

- Time of day.
- Witnesses.
- Physical evidence.
- Player relationships.
- Victim relationships.
- Existing disputes.
- Household circumstances.
- Economic dependencies.
- Personality distributions.
- Player behaviour following the murder.

After the murder, allow the simulation to proceed autonomously.

**Do not explicitly script the resulting narrative.**

The simulation should be capable of producing outcomes such as:

- Discovery of the body.
- Failure to discover the body immediately.
- Missing-person concerns.
- Grief.
- Fear.
- Rumour propagation.
- Concealment of evidence.
- False accusations.
- Investigations.
- Retaliation.
- Witness intimidation.
- Financial hardship.
- Changes in employment.
- Inheritance disputes.
- Changes in social relationships.
- Unresolved crimes.

None of these outcomes should be guaranteed unless logically required by the circumstances.

The murder mechanic must use the same general-purpose systems that future forms of violence, accidents, disappearances and natural deaths will use.

## 15. Player interaction

Treat the player as an ordinary entity within the simulation, with access to the same fundamental action mechanisms as NPCs.

For the MVP, support:

- Movement.
- Observation.
- Waiting.
- Conversation through structured interactions.
- Employment.
- Trading.
- Giving gifts.
- Theft.
- Lying.
- Accusation.
- Reporting information.
- Physical attacks.
- Murder.
- Concealing evidence.

Implement these through a CLI or lightweight developer interface.

Separate player-visible information from unrestricted developer inspection.

The player must be able to experience the simulation without seeing internal utility scores, relationship values or hidden objective state.

## 16. Causality and observability

Build a causal event graph that enables developers and LLMs to investigate significant outcomes.

Every significant event should retain, where applicable:

- A unique identifier.
- Simulation timestamp.
- Participants.
- Location.
- Relevant state changes.
- Initiating action.
- Contributing circumstances.
- Parent events.
- Decision rationale.
- Resulting events.

Support queries such as:

- Why did Margaret accuse John?
- How did William learn about the murder?
- Who currently believes Thomas is alive?
- Why did the price of bread increase?
- Which events contributed to the apprentice leaving the village?
- What downstream consequences followed the player's actions?

Explanations must be grounded in recorded simulation evidence.

Distinguish recorded decision dependencies from inferred or counterfactual causation.

Provide machine-readable JSON output for automated interrogation.

## 17. Simulation inspector

Build a lightweight development interface that exposes:

- A spatial representation of the village.
- Individual NPC profiles.
- Relationship graphs.
- Household information.
- Inventories and ownership.
- Memories and beliefs.
- Current goals and plans.
- Decision evaluations.
- Information propagation.
- Event history.
- Causal graphs.
- Population statistics.
- Economic statistics.
- Performance metrics.
- Simulation controls.

Support:

- Pause.
- Resume.
- Single-event stepping.
- Fast-forward.
- Snapshot creation.
- Snapshot restoration.
- Timeline branching.
- Deterministic replay.
- Entity inspection.
- Controlled world interventions.

The inspector is a development tool and does not need production-quality game graphics.

## 18. Counterfactual experimentation

Support branching the simulation from a shared snapshot.

For example:

- Timeline A — Thomas remains alive.
- Timeline B — Thomas is murdered without witnesses.
- Timeline C — Thomas is murdered in front of his apprentice.
- Timeline D — Thomas dies naturally.

Advance all timelines by configurable periods and compare their outcomes.

Measure:

- Population changes.
- Household wealth.
- Relationship changes.
- Information propagation.
- Crime outcomes.
- Emotional states.
- Employment changes.
- Economic consequences.
- Differences in individual life trajectories.

Use deterministic, independently keyed random streams to minimize unrelated divergence caused by differences in random-number consumption.

Provide a structured timeline comparison report.

## 19. Emergence and predictability testing

Develop an automated experimentation framework that executes the same scenario across at least 1,000 configurable world seeds.

Investigate:

- Distribution of outcomes.
- Sensitivity to initial conditions.
- Sensitivity to player interventions.
- Frequency of unexpected but explainable consequences.
- Information leakage.
- Dominant player strategies.
- Behavioural diversity.
- Systemic stability.
- Degenerate behavioural loops.
- NPC inactivity and deadlocks.

Measure whether differences in personality, relationships, beliefs and circumstances materially affect outcomes.

Avoid optimizing for randomness alone. An unpredictable simulation with incoherent behaviour does not satisfy the project's objectives.

Produce reproducible reports for each experiment.

## 20. Performance and scalability

Establish reproducible benchmarks from the beginning.

The following are aspirational engineering targets to validate experimentally, not assumed capabilities.

| Metric | Initial target |
|---|---:|
| Default population | 50 |
| Scale test populations | 100, 1,000, 10,000 |
| Long-term population ambition | 1,000,000 |
| Core persistent person data | ≤512 bytes average |
| Active simulation memory per person | ≤16 KB average |
| 50-person simulation throughput | ≥1 simulated day per real second |
| Deterministic replay | Identical state hashes |
| Long-running stability test | 10 simulated years |

Measure memory for relationships, memories, event history and indexes separately.

Benchmark:

- Events processed per second.
- Simulated days per second.
- Decision-making cost.
- Memory consumption.
- Allocation frequency.
- Cache behaviour where practical.
- Snapshot size.
- Serialization throughput.
- Historical storage growth.
- Scaling characteristics.

Record hardware, compiler settings and simulation configuration alongside results.

Where targets are missed, identify bottlenecks and propose measured improvements.

## 21. Narrative extensibility

Design the architecture to eventually support an independent narrative director.

Future capabilities may include:

- Authored historical events.
- Political crises.
- Succession disputes.
- Famines.
- Wars.
- Religious conflict.
- Personal story opportunities.
- Recurring characters.
- Unresolved historical conflicts.

The narrative director should be capable of identifying and introducing meaningful circumstances while respecting established simulation facts.

Do not implement a full narrative director during the MVP.

Ensure the murder scenario can eventually be expressed as an external intervention using the same interfaces available to future narrative systems.

## 22. Explicit non-goals

Do not implement the following during the MVP:

- 3D graphics.
- Character animation.
- Real-time physical combat.
- Advanced physics.
- Multiplayer.
- Full kingdom simulation.
- Large-scale warfare.
- Comprehensive procedural terrain.
- Advanced genetics.
- Full political simulation.
- Voice acting.
- Production dialogue generation.
- Runtime dependency on LLMs.
- Production-quality game UI.

Preserve appropriate extension points without implementing speculative functionality.

## 23. Development milestones

| Milestone | Deliverable |
|---|---|
| M0 | Architecture, specifications and verification strategy |
| M1 | Deterministic simulation kernel |
| M2 | Entities, time, locations and action resolution |
| M3 | Individuals, households and relationships |
| M4 | Knowledge, memories and information propagation |
| M5 | Autonomous decisions and daily routines |
| M6 | Minimal economy and ownership |
| M7 | Mortality, crime and investigation |
| M8 | Player interaction and murder scenario |
| M9 | Simulation inspector and causal analysis |
| M10 | Branching timelines and automated experiments |
| M11 | Performance optimization and scalability evaluation |

Every milestone must include appropriate automated tests, benchmarks, documentation and reproducible demonstrations.

Keep the project executable throughout development.

## 24. Definition of done

The MVP is complete when we can:

1. Generate a functioning medieval village from a seed.
2. Advance it autonomously through 180 days of simulated history.
3. Inspect the resulting social and economic relationships.
4. Introduce a player-controlled individual.
5. Murder a villager without a predetermined narrative response.
6. Observe information propagating through the population.
7. Observe meaningful social and economic consequences.
8. Interrogate the causes of significant NPC decisions.
9. Restore an earlier snapshot and alter the player's actions.
10. Compare the resulting timelines.
11. Execute the scenario across 1,000 world seeds.
12. Demonstrate deterministic replay.
13. Demonstrate successful bounded model checking of critical specifications.
14. Produce a documented performance and scalability report.
15. Demonstrate materially different, causally coherent outcomes arising from different initial circumstances.

## 25. Initial instructions to the development agent

Begin with Milestone 0.

Before implementing production systems:

1. Review the entire project vision.
2. Identify contradictions, feasibility concerns and underspecified requirements.
3. Propose the minimal simulation kernel.
4. Define the semantics of time, actions, events, observations and state transitions.
5. Establish the Rust workspace and repository structure.
6. Create the initial TLA+ specifications and TLC configurations.
7. Establish the verification and benchmarking pipeline.
8. Create a persistent architectural decision record.
9. Create an `AGENTS.md` that preserves the project's engineering philosophy, design constraints and development workflow across future LLM sessions.
10. Create a milestone backlog with explicit dependencies and acceptance criteria.
11. Proceed with implementation incrementally, validating each milestone before moving forward.

Maintain a living record of architectural decisions, known limitations, experimental results and unresolved questions.

Challenge assumptions where necessary. Prefer experimental evidence over intuition. Never claim formal verification, performance improvements or emergent behaviour without supporting evidence.

The ultimate measure of success is whether the simulation can produce a coherent, emotionally compelling sequence of events that its own developers did not anticipate.

---

**One recommendation:** I'd save this as `VISION.md` in the repository and treat it as the project's long-term design contract. Keep `AGENTS.md` focused on how agents work within the repository, and maintain separate specifications for each subsystem. That separation should help prevent architectural drift as the codebase grows across hundreds of LLM development sessions.