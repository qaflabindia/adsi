# Digital Seed of Intelligence (DSI)

## A developmental framework for autonomous agent systems

The fundamental correction is that **DSI is a separate framework, not another version of AAWDS.**

We now have three complementary frameworks, each addressing a different engineering problem.

| Framework | Fundamental question |
|--------|--------|
| **DSI — Digital Seed of Intelligence** | How does an agent originate, develop, specialise, evolve and propagate? |
| **AAWDS — AI Agent Workflow Design Stack** | How is an agent architected and how does it execute? |
| **TAGOF — Enterprise AI Governance and Control Framework** | How is the agent governed, controlled, monitored and assured? |

DSI is the developmental framework. AAWDS is the architectural framework. TAGOF is the governance and assurance framework.

**Agent-DSI is the reference implementation of these three frameworks working together.**

AAWDS retains its original deployment envelope and five execution layers. TAGOF retains its risk-proportionate, evidence-led governance structure. Neither needs to be renamed using biological terminology. fileciteturn2file2L75-L92 fileciteturn2file3L108-L121

## 1\. The DSI tree model

The original tree analogy should be retained as the conceptual structure of DSI.

DSI conceptual model, using banyan growth as an analogy for independently operating descendant agents.

The tree describes the relationship between the initial intelligence, its acquired capabilities, its operational environment and its descendants. It does not prescribe software module names.

## 2\. DSI-to-AAWDS architectural mapping

| DSI concept | Digital engineering equivalent | AAWDS mapping |
|--------|--------|--------|
| Seed | Minimal installable agent runtime | Initial complete tuple |
| DNA | Developmental specification | Configuration and adaptation instructions |
| Germination | Initialisation and environment discovery | E + L1 + L3 |
| Soil | Operating environment | L1 environment + deployment context |
| Nutrients | Information, models, tools and compute | L1 capability surface + resource constraints |
| Roots | Memory, knowledge and evidence | E.adaptation + L1 memory I/O |
| Trunk | Foundational operational capabilities | L1 + L3 |
| Branches | Acquired domain-specific capabilities | L1 + L2 + L3 |
| Leaves | Task-specific human interfaces | External interaction surface using governed L1 capabilities |
| Photosynthesis | Knowledge synthesis and learning | L2 + E.adaptation |
| Growth | Capability acquisition | E.adaptation + governed L1 extensions |
| Immune system | Preventive, detective and corrective controls | L5 + TAGOF |
| Pruning | Capability deprecation and rollback | E.adaptation + L5 |
| Fruits | Verified deliverables and outcomes | L1 execution + L5 output validation |
| Aerial roots | Persistent descendant agent instantiation | DSI propagation protocol |
| Banyan expansion | Recursively instantiated agent systems | Multiple AAWDS tuples under governed relationships |

This mapping is deliberately many-to-many. A biological concept does not necessarily correspond to exactly one execution layer.

For example, a root is not exclusively L1 because durable knowledge belongs to the adaptation horizon, whereas memory access is part of the capability surface. That distinction is consistent with AAWDS §8.5.

## 3\. DSI developmental mechanisms

DSI defines how an agent moves from one developmental state to another.

| Mechanism | Engineering responsibility |
|--------|--------|
| Germination | Initialise the agent and discover authorised resources |
| Development | Acquire capabilities in response to objectives |
| Specialisation | Develop domain-specific expertise |
| Transmutation | Convert reasoning into reusable executable intelligence |
| Transfiguration | Generate task-specific interfaces and functional configurations |
| Assimilation | Consolidate verified knowledge and experiences |
| Evolution | Improve existing capabilities and architectural configurations |
| Pruning | Retire obsolete, redundant or defective capabilities |
| Propagation | Instantiate a separately governed descendant agent |

These mechanisms operate across AAWDS layers rather than becoming additional layers.

## 4\. The banyan principle

Every descendant has its own AAWDS architecture, persistent identity, objectives, permissions, memory and adaptation lifecycle.

The distinction is fundamental\:

- **Branching\:** Develop additional capabilities within an existing agent.
- **Delegation\:** Instantiate a worker for a particular objective.
- **Propagation\:** Establish another persistent agent capable of its own development and further authorised propagation.

Lineage is not the same as L4 coordination topology. Agents descended from the same seed need not participate in the same execution workflow.

## 5\. DSI-to-TAGOF governance mapping

TAGOF provides the existing control foundation for governed development.

| Developmental activity | TAGOF controls |
|--------|--------|
| Capability acquisition | TOL-01, TOL-02, AGT-01 |
| Consequential execution | AGT-02, AGT-03 |
| Persistent memory | AGT-04, AGT-05 |
| Agent isolation | AGT-06 |
| Action traceability | AGT-07 |
| Authority inheritance | AGT-08 |
| Emergency termination | AGT-09 |
| Evolutionary changes | CHG-01 to CHG-05 |

Importantly, TAGOF identifies tool additions, prompt changes and architectural changes as material changes requiring applicable change controls. Agent self-evolution must operate through these controls rather than bypass them.

## 6\. Rearranged project structure

```text
Agent-DSI/
│
├── specifications/
│   ├── DSI.md
│   ├── AAWDS.md
│   ├── TAGOF.md
│   ├── DSI_AAWDS_MAPPING.md
│   ├── DSI_TAGOF_MAPPING.md
│   ├── CONSTITUTION.md
│   ├── TRANSMUTATION.md
│   ├── TRANSFIGURATION.md
│   ├── EVOLUTION.md
│   ├── PROPAGATION.md
│   ├── FUTURE_STATE.md
│   └── ACCEPTANCE.md
│
├── runtime/                 # Rust
│   └── src/
│       ├── envelope/        # E
│       ├── capability/      # L1
│       ├── control/         # L3
│       ├── coordination/    # L4
│       ├── governance/      # L5
│       ├── development/     # DSI mechanisms
│       └── ipc/
│
├── intelligence/            # Python
│   └── agent_dsi/
│       ├── cognition/       # L2
│       ├── capability/      # Capability generation
│       ├── adaptation/      # E.adaptation
│       └── development/     # Development proposals
│
├── interface/               # Compact transfigurable UI
├── contracts/
├── evaluations/
├── tests/
├── installer/
└── scripts/
```

This structure maintains AAWDS terminology while providing explicit implementation boundaries for DSI developmental mechanisms.

The source repository remains compact. Acquired capabilities and descendant instances reside in separately governed runtime storage.

## 7\. Consolidated framework document

**Digital Seed of Intelligence — Framework and Mapping**

Markdown · 14 sections · Standalone specification

[Download DSI_Framework_and_Mapping.md](sandbox:/mnt/data/DSI_Framework_and_Mapping.md)

The document includes the original tree analogy, complete AAWDS mapping, TAGOF control crosswalk, primordial capabilities, developmental lifecycle, banyan propagation, selective inheritance, repository structure, runtime structure, minimum delivery scope, future-state instructions and acceptance criteria.

The original AAWDS and TAGOF documents remain unchanged. DSI is a proposed independent framework. Its propagation protocol, declarative UI renderer and package-based evolution mechanisms require implementation and validation; no functional or compliance claims are made.

---

## The final conceptual separation

**DSI — Developmental Intelligence**

How intelligence originates, grows, evolves and propagates.

**AAWDS — Architectural Intelligence**

How intelligence is structured and executed.

**TAGOF — Governance and Assurance**

How intelligence remains controlled, accountable and verifiable.

**Agent-DSI — The reference implementation**

The minimum digital seed that brings all three frameworks together.

**We develop the seed. The frameworks prescribe how it becomes the tree.**
