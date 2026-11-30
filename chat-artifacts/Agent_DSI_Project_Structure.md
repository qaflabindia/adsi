# Agent-DSI

### Digital Seed of Intelligence

**Architectural principle: Deliver the seed, encode the DNA, enable the growth.**

The folder structure itself should reflect the biological architecture. We should avoid creating hundreds of predefined modules for capabilities that Agent-DSI is expected to acquire through self-evolution.

I recommend separating the **primordial seed**, which we develop, from the **living organism**, which Agent-DSI progressively develops.

## 1\. Repository structure — what we develop

```text
Agent-DSI/
│
├── README.md
├── Cargo.toml
├── Cargo.lock
├── pyproject.toml
├── uv.lock
├── .gitignore
│
├── dna/
│   ├── GENESIS.md
│   ├── CONSTITUTION.md
│   ├── TRANSMUTATION.md
│   ├── TRANSFIGURATION.md
│   ├── EVOLUTION.md
│   ├── INTELLIGENCE.md
│   ├── FUTURE_STATE.md
│   └── MANIFEST.json
│
├── seed/
│   │
│   ├── nucleus/                    # Rust — protected kernel
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── lifecycle.rs
│   │       ├── supervisor.rs
│   │       ├── policy.rs
│   │       ├── sandbox.rs
│   │       ├── scheduler.rs
│   │       ├── storage.rs
│   │       ├── resources.rs
│   │       ├── audit.rs
│   │       └── bridge.rs
│   │
│   ├── cognition/                  # Python — intelligence
│   │   ├── __init__.py
│   │   ├── worker.py
│   │   ├── discover.py
│   │   ├── understand.py
│   │   ├── reason.py
│   │   ├── create.py
│   │   ├── execute.py
│   │   ├── verify.py
│   │   ├── remember.py
│   │   ├── reflect.py
│   │   ├── evolve.py
│   │   └── transfigure.py
│   │
│   ├── membrane/                   # Compact human interface
│   │   ├── src-tauri/
│   │   └── src/
│   │       ├── shell/
│   │       ├── conversation/
│   │       ├── renderer/
│   │       ├── interaction/
│   │       ├── notifications/
│   │       └── controls/
│   │
│   └── primordial/                 # Essential initial tools
│       ├── filesystem/
│       ├── internet/
│       ├── terminal/
│       ├── models/
│       ├── memory/
│       ├── clock/
│       └── registry/
│
├── germination/
│   ├── bootstrap.py
│   ├── environment.py
│   ├── prerequisites.py
│   ├── initialise.py
│   └── healthcheck.py
│
├── immunity/
│   ├── policies/
│   ├── permissions/
│   ├── sandbox_profiles/
│   ├── evaluators/
│   ├── sealed_tests/
│   └── recovery/
│
├── protocols/
│   ├── capability.schema.json
│   ├── objective.schema.json
│   ├── action.schema.json
│   ├── memory.schema.json
│   ├── event.schema.json
│   ├── skill.schema.json
│   ├── interface.schema.json
│   └── evaluation.schema.json
│
├── tests/
│   ├── unit/
│   ├── integration/
│   ├── security/
│   ├── germination/
│   ├── transfiguration/
│   └── evolution/
│
├── benchmarks/
├── installer/
├── scripts/
└── docs/
```

This is the proposed seed repository, not the entire future organism.

## 2\. Living organism — what Agent-DSI develops

The following directory structure is created during germination in the user's application-data directory. It is not bundled with a collection of predeveloped domain capabilities.

```text
agent-dsi-home/
│
├── identity/
│   ├── identity.json
│   ├── profile.json
│   └── lineage.json
│
├── roots/                         # Persistent intelligence
│   ├── memory.sqlite
│   ├── knowledge/
│   ├── evidence/
│   ├── experiences/
│   └── indexes/
│
├── nutrients/                     # Discovered resources
│   ├── models/
│   ├── sources/
│   ├── resources/
│   └── catalogues/
│
├── trunk/                         # Acquired general capabilities
│   ├── skills/
│   ├── tools/
│   ├── workflows/
│   └── registry/
│
├── branches/                      # Emergent specialisations
│   └── <acquired-domain>/
│       ├── manifest.json
│       ├── knowledge/
│       ├── skills/
│       ├── tools/
│       ├── workflows/
│       └── evaluations/
│
├── leaves/                        # Dynamic interfaces
│   ├── layouts/
│   ├── components/
│   ├── dashboards/
│   ├── forms/
│   └── applications/
│
├── photosynthesis/                # Learning and consolidation
│   ├── observations/
│   ├── reflections/
│   ├── dreams/
│   ├── hypotheses/
│   └── lessons/
│
├── growth/                        # Evolution laboratory
│   ├── proposals/
│   ├── experiments/
│   ├── candidates/
│   ├── evaluations/
│   └── promotions/
│
├── pruning/                       # Lifecycle management
│   ├── deprecated/
│   ├── superseded/
│   ├── quarantine/
│   └── rollback/
│
├── fruits/                        # Useful outcomes
│   ├── deliverables/
│   ├── reports/
│   ├── applications/
│   └── evidence/
│
├── metabolism/                    # Operational state
│   ├── objectives/
│   ├── tasks/
│   ├── commitments/
│   ├── schedules/
│   ├── budgets/
│   └── checkpoints/
│
├── immunity/                      # Governance state
│   ├── approvals/
│   ├── incidents/
│   ├── audit/
│   └── attestations/
│
├── genome/                        # Versioned DNA references
│   ├── active.json
│   ├── amendments/
│   └── history/
│
├── workspace/                     # Temporary execution
└── backups/
```

All domain-specific branches should emerge from actual demand.

For example, Agent-DSI may eventually develop branches for finance, research, education, software engineering or personal administration. None of these needs to be developed or shipped initially.

## 3\. Biological architecture

## 4\. Digital DNA — developmental instructions

The DNA is the most important documentation in the entire project.

| DNA file | Developmental instruction |
|--------|--------|
| `GENESIS.md` | Identity, purpose, germination and initialisation |
| `CONSTITUTION.md` | Immutable-by-agent governance boundaries |
| `TRANSMUTATION.md` | Transform reasoning into reusable skills, tools and executable procedures |
| `TRANSFIGURATION.md` | Dynamically transform the UI according to objectives |
| `EVOLUTION.md` | Acquire, experiment, evaluate, optimise, promote and prune |
| `INTELLIGENCE.md` | Reasoning, learning, memory, reflection and dreaming |
| `FUTURE_STATE.md` | Complete catalogue of intended future capabilities |
| `MANIFEST.json` | DNA versions, integrity hashes and compatibility information |

`FUTURE_STATE.md` should incorporate everything discussed in the previous CAPSULE architecture, including all 27 UI capabilities, personal assistant intelligence, stakeholder management, autonomous research, dreaming, code generation and continuous optimisation.

**The DNA describes the destination. It does not require the destination to be implemented before installation.**

The Rust kernel must enforce the constitution independently of its Markdown representation.

## 5\. Ten primordial intelligence capabilities

| Primordial capability | Source module | Responsibility |
|--------|--------|--------|
| Discover | `discover.py` | Explore environment, resources, models and tools |
| Understand | `understand.py` | Interpret objectives, instructions and context |
| Reason | `reason.py` | Strategise, plan and identify capability gaps |
| Create | `create.py` | Generate tools, skills, workflows and artefacts |
| Execute | `execute.py` | Request governed execution |
| Verify | `verify.py` | Coordinate independent evaluation |
| Remember | `remember.py` | Retrieve and consolidate persistent intelligence |
| Reflect | `reflect.py` | Learn from experiences and failures |
| Evolve | `evolve.py` | Coordinate capability acquisition and improvement |
| Transfigure | `transfigure.py` | Generate task-specific interfaces |

These are initial entry points, not requirements to implement each capability in a single file. Split them into cohesive modules when necessary, retaining the hard maximum of 1,000 lines per handwritten source file.

## 6\. The living evolutionary cycle

The cycle is event-driven, not an endlessly running reasoning loop. Agent-DSI germinates, responds to demand, acquires capabilities, consolidates experience and returns to a resource-efficient dormant state.

## 7\. Transfiguration of the UI

The membrane is the only permanent user interface. Everything else is dynamically rendered according to demand.

**Agent-DSI**

Default compact form

**Consolidate experience and contract**

Return to the compact form

Initially, the membrane only needs conversation, declarative rendering, artefact previews, status, approvals and emergency controls.

Specialised interfaces are acquired or generated later.

## 8\. Protected versus evolutionary components

| Directory | Agent may autonomously modify? |
|--------|--------|
| `dna/` | No — propose amendments only |
| `seed/nucleus/` | No |
| `seed/cognition/` | Propose reviewed updates only |
| `seed/membrane/` | Propose reviewed updates only |
| `immunity/` in repository | No |
| `protocols/` | Propose compatible extensions |
| `roots/` | Yes, through governed memory APIs |
| `nutrients/` | Yes |
| `trunk/` | Yes, after verification |
| `branches/` | Yes |
| `leaves/` | Yes, within renderer restrictions |
| `photosynthesis/` | Yes |
| `growth/` | Yes, within experimental boundaries |
| `pruning/` | Yes, subject to retention policy |
| `fruits/` | Yes |
| `metabolism/` | Through governed runtime APIs |

These restrictions require actual process and filesystem enforcement. Directory names alone do not establish security boundaries.

## 9\. Minimum delivery acceptance

Agent-DSI should be considered successfully germinated when it can demonstrate the following without developers prebuilding the requested domain capability\:

1. Install and initialise itself.
2. Discover its authorised environment.
3. Read its digital DNA.
4. Receive an unfamiliar objective.
5. Identify a missing capability.
6. Discover or develop that capability.
7. Independently verify it.
8. Generate an appropriate interface.
9. Complete the authorised objective.
10. Preserve the acquired capability.
11. Reuse it following a restart.
12. Demonstrate measurable improvement or successful reuse.

The proposed folder structure is a design specification, not an existing implementation. I have chosen biological naming for architectural boundaries while retaining descriptive filenames for engineering maintainability.

---

# Agent-DSI

**Digital Seed of Intelligence**

> The seed is developed.
> The DNA is encoded.
> The organism evolves.
> The interface transfigures.
> The intelligence accumulates.

**We deliver the seed, not the tree.**
