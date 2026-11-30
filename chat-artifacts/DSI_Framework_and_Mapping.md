# Digital Seed of Intelligence (DSI)
## Developmental framework and mapping to AAWDS v0.2 and TAGOF v1.4

**Status:** Proposed working specification — v0.1  
**Reference implementation:** Agent-DSI  
**Design objective:** Document the complete future state; deliver the minimum executable seed capable of governed development.

## 1. Separation of frameworks

DSI is a developmental framework, not a replacement for the AI Agent Workflow Design Stack (AAWDS) or the Enterprise AI Governance and Control Framework (TAGOF).

- DSI describes origination, growth, specialisation, transmutation, transfiguration, evolution, pruning and propagation.
- AAWDS describes the architecture of an agent system at a selected configuration: deployment envelope E and execution layers L1–L5.
- TAGOF describes governance, controls, monitoring, accountability and assurance. Its enterprise obligations are applied according to deployment context and risk; local deployment is not evidence of enterprise compliance.
- Agent-DSI is the proposed Rust + Python reference implementation, with a compact human interface.

The biological analogy is conceptual. Software modules retain engineering names. The source frameworks remain independently versioned and unchanged.

## 2. The digital tree model

| DSI concept | Engineering equivalent | AAWDS mapping |
|---|---|---|
| Seed | Minimal installable agent runtime | Initial complete tuple |
| DNA | Versioned developmental instructions | Architecture configuration and adaptation instructions |
| Germination | Bootstrap and environment discovery | E + L1 + L3 |
| Soil | Authorised operating environment | L1 environment + deployment context |
| Nutrients | Information, models, tools and compute | L1 + resource constraints |
| Roots | Persistent memory, knowledge, evidence | E.adaptation + L1 memory I/O |
| Trunk | Foundational operational capabilities | L1 + L3 |
| Branches | Acquired domain specialisations | L1 + L2 + L3 |
| Leaves | Dynamic human-facing interfaces | External interaction surface + governed L1 access |
| Photosynthesis | Learning and knowledge synthesis | L2 + E.adaptation |
| Growth | Capability acquisition | E.adaptation + governed L1 extensions |
| Immune system | Prevention, detection, correction and assurance | L5 + TAGOF |
| Pruning | Deprecation, revocation, rollback | E.adaptation + L5 |
| Fruits | Verified deliverables and useful outcomes | L1 + L5 output validation |
| Aerial roots | Provisioning of persistent descendants | DSI propagation protocol |
| Banyan expansion | Recursively instantiated agent systems | Multiple AAWDS tuples with explicit relationships |

The mapping is many-to-many. Within-run state and memory operations are L1; durable knowledge is E.adaptation. A branch is a specialisation, not necessarily a separate process or agent. A leaf is a view, not permission. A descendant is a separately registered agent, not just a domain skill.

Banyan aerial roots remain connected to the same biological tree; DSI deliberately extends this analogy to logically independent, separately governed digital agents. Independence means separate identity, lifecycle and authority, not necessarily a separate executable or machine.

## 3. AAWDS: the architecture of each seed and descendant

Preserve S = ⟨E, L1, L2, L3, L4, L5⟩.

| Coordinate | Seed implementation | Growth target |
|---|---|---|
| E.trigger | Sync requests; event mode for authorised scheduling | Batch and continuous event consumption where justified |
| E.adaptation | Persistent memory and controlled extension protocol | Verified self-improvement |
| L1 capability surface | Typed tools, retrieval, memory I/O, constrained execution and environment discovery | Acquired tools, skills, integrations, executable workflows |
| L2 cognition | Reactive or plan-first for mixed-control tasks | Reflective, branching, stochastic or utility-driven as justified |
| L3 control locus | Static where possible; bounded mixed for novel work | Evidence-driven control selection; model-directed only if justified and constrained |
| L4 coordination | n=1; topology undefined | Hierarchical/graph or other justified topology |
| L5 governance | Input, action, output and cross-cutting controls | Risk-specific assurance and aggregation where needed |

AAWDS defines L2 as undefined for static L3, and topology as undefined for cardinality 1. Governance interposes at boundaries; it is not a serial stage. Multiple trigger modes describe supported deployment profiles, not an additional formal tuple value. Per-run configurations select one supported value at each conditional coordinate.

A new tool package can change concrete capability bindings without changing the coarse AAWDS category set. Therefore a DSI developmental record must retain a versioned architecture profile, package hashes and configuration references, not simply the tuple. The tuple characterises a configuration; it does not represent the full runtime or an execution trace.

AAWDS §3.8 and §8 acknowledge limitations around runtime capability extension, self-modification, inter-system composition, streaming and human participation. DSI supplies project-specific protocols for bounded changes and descendants; it does not claim to resolve those research gaps in general.

## 4. Primordial functions

| Function | AAWDS relationship |
|---|---|
| Discover environment, models, resources, tools | L1 + L2 when interpretation is needed |
| Understand objectives and developmental instructions | L2; static validation at L3 |
| Reason and plan | L2 within L3 limits |
| Create capabilities and interfaces | L1 + L2 + L3 |
| Execute authorised actions | L1 + L3, intercepted by L5 |
| Verify outcomes | L5, with deterministic or independent evaluators and optional L2 critique |
| Remember | L1 memory I/O + E.adaptation |
| Reflect | L2 reflective + E.adaptation |
| Evolve | E.adaptation + DSI evolution protocol |
| Transfigure | Human interaction surface + governed L1–L3 |
| Propagate | DSI propagation protocol + L5; L4 only if agents coordinate |

These are composable functions rather than eleven new layers or a requirement for eleven permanent processes.

## 5. Developmental lifecycle

1. Germinate: verify release and specification versions; establish identity, authorisation, storage and available resources.
2. Observe demand: receive an objective or authorised event; identify missing knowledge or capability.
3. Resolve: reuse existing verified capability first, discover compatible resources second, generate a candidate only when necessary.
4. Experiment: execute in an approved isolated environment; candidate has no production authority.
5. Verify: independent tests against an explicit objective and baseline; check security, quality and cost.
6. Promote: require applicable change approval; register immutable package version and narrowly scoped binding.
7. Perform: execute objective, render appropriate interface and verify results.
8. Consolidate: persist evidence, experience and reusable knowledge; distinguish observation, hypothesis and verified result.
9. Prune: disable obsolete or regressed capabilities; retain audit evidence and known-good recovery references.
10. Propagate: if a separately authorised persistent agent is warranted, request provisioning under the propagation policy.

These are transition types, not a mandatory sequence for every task. Routine static execution needs no capability generation or LLM call. Growth occurs on demand or on approved resource-bounded maintenance events. Idle operation does not imply continuous model inference.

## 6. Four development operations

- Transmutation: transform a successful reasoning procedure into a reusable rule, query, skill, tool or workflow. No mandatory progression to Rust/WASM; optimise based on measured benefit.
- Transfiguration: generate a task-specific interaction layout and authorised capability bindings; restore compact UI when the task ends. No arbitrary privileged frontend code.
- Evolution: change approved capabilities, prompts, workflows or architecture configuration of the same identity. Preserve prior versions and enforce rollback.
- Propagation: provision a new agent identity with its own architecture profile, objectives, permissions, memory and lifecycle. This is distinct from creating a temporary L4 worker.

Let D_i(v) be the developmental state of agent i at revision v, including AAWDS profile S_i(v), verified capability manifest, memory references and governance policy version. Evolution changes D_i(v) to D_i(v+1) after approval; the identity remains i. Propagation creates D_j(0), where j differs from i, with a recorded parent and selected approved inheritance. Neither operation is itself a permission grant.

## 7. Banyan propagation

A seed may develop a domain specialisation as a capability within the same agent. Where persistent separation is justified, the owner may authorise a descendant agent specialised for that domain. The descendant may itself request further authorised descendants. A root agent and its descendants may operate independently; optional collaboration is a separate coordination relationship. A lineage graph records provenance, not necessarily the live L4 execution topology.

Minimum provisioning: local registered instances only, using an existing reviewed runtime and selected verified packages. No arbitrary copying or distribution to new hosts. A separate trusted provisioning service validates purpose, parent authority, aggregate resource and descendant quotas, depth limit, identity uniqueness, retention policy, explicit approval and required controls. Fail closed on missing authorisation. No implicit further propagation authority. Termination and revocation must work independently of cooperation by the agent. Network federation is a later, separately reviewed capability.

| Inherit or reference | Initialise separately |
|---|---|
| Protected constitution baseline | Identity and owner assignment |
| Approved developmental specification | Objectives and lifecycle |
| Verified runtime version and selected packages | Permissions and credentials |
| Selected strategies/workflows | Resource budgets |
| Explicitly approved knowledge subset | Private memory and audit scope |
| Lineage provenance | Further propagation authority |

No automatic copying of secrets, personal history or unrestricted network access. Descendants cannot expand inherited delegated scope; authority beyond that scope must originate independently from the owner. No descendant may amend the protected constitution, evaluator, sandbox or approval rules.

## 8. TAGOF mapping: governance is executable

The mapping below is a selected seed control crosswalk, not a full TAGOF compliance assessment. Source: TAGOF v1.4 Part V, Domains 6, 10 and Change Management; prompt controls from Domain 4.

| DSI transition / risk | TAGOF control reference | Minimum evidence |
|---|---|---|
| Tool discovery, binding and invocation | TOL-01, TOL-02, TOL-06; AGT-01 | Authorised registry, scoped policy, denied-action test |
| Consequential actions | TOL-03, TOL-04; AGT-02, AGT-03 | Reversibility class, approval record |
| External instructions and tool output | PRM-06, PRM-08 | Adversarial fixtures, detection and containment logs |
| Memory consolidation and inheritance | AGT-04, AGT-05 | Explicit cross-session design approval, retention and access tests |
| Delegation and propagation | AGT-06, AGT-08 | Credential isolation, non-escalation tests |
| Execution trace | TOL-05, AGT-07 | Attributable tool and action records |
| Emergency stop | AGT-09 | Tested halt and revocation |
| Output and deliverable validation | OUT-01–OUT-06 as applicable | Validation evidence, disclosure and corrective handling |
| Capability addition or material change | CHG-01–CHG-05 | Risk re-evaluation, system card, approval and monitoring |

TAGOF treats tool additions, system-prompt changes and architecture changes as material changes. Self-evolution must not bypass these gates. Low-risk changes may be streamlined only through formally approved governance arrangements consistent with the applicable tier; the agent cannot grant its own exemptions. Protected runtime amendments require a separately reviewed release.

TAGOF distinguishes preventive, detective and corrective controls, and design, operating and outcome assurance. Apply all relevant types; policy prose is not an enforcement mechanism. Actual governance evidence is needed before claiming conformity.

## 9. Source repository: architecture ownership

The following is a proposed minimal ownership structure. A directory does not mandate an immediate implementation. Avoid placeholder modules; create code only for working slices.

```text
Agent-DSI/
├── README.md
├── Cargo.toml
├── Cargo.lock
├── pyproject.toml
├── uv.lock
├── specifications/
│   ├── DSI.md                         # Developmental framework
│   ├── AAWDS.md                       # Independent reference
│   ├── TAGOF.md                       # Independent reference
│   ├── DSI_AAWDS_MAPPING.md
│   ├── DSI_TAGOF_MAPPING.md
│   ├── CONSTITUTION.md
│   ├── TRANSMUTATION.md
│   ├── TRANSFIGURATION.md
│   ├── EVOLUTION.md
│   ├── PROPAGATION.md
│   ├── FUTURE_STATE.md
│   └── ACCEPTANCE.md
├── contracts/                         # Versioned IPC/data contracts
├── runtime/                           # Rust
│   └── src/
│       ├── envelope/                  # E
│       ├── capability/                # L1
│       ├── control/                   # L3
│       ├── coordination/              # L4; provision when needed
│       ├── governance/                # L5, interposition
│       ├── development/               # DSI lifecycle enforcement
│       └── ipc/
├── intelligence/                      # Python, isolated worker
│   └── agent_dsi/
│       ├── cognition/                 # L2
│       ├── capability/                # L1 proposal/generation
│       ├── adaptation/                # E, learning proposals
│       └── development/               # DSI development proposals
├── interface/                         # Compact Tauri shell
│   ├── src-tauri/
│   └── src/                          # Conversation, renderer, controls
├── evaluations/                       # Protected tests and fixtures
├── tests/
├── installer/
└── scripts/
```

Use cohesive source files and a hard 1,000-line limit for handwritten source, with explicit exceptions only for generated bindings. Rust owns policy and operational effects; Python proposes and experiments through governed IPC. Generated Python must not execute in the protected process. OS-level isolation must be verified before arbitrary generated-code execution; otherwise restrict acquisition to declarative capabilities and reviewed packages.

## 10. Runtime data layout

```text
agent-dsi-data/
├── registry.sqlite                     # Identities, lineage, versions
├── packages/                           # Verified immutable packages
├── instances/
│   └── <agent-id>/
│       ├── manifest.json
│       ├── architecture.json
│       ├── state.sqlite                # E, memory, tasks, schedules
│       ├── capabilities/               # L1 active binding references
│       ├── strategies/                 # L2
│       ├── workflows/                  # L3
│       ├── interfaces/                 # Transfiguration specifications
│       ├── development/                # Candidate/experiment references
│       ├── artefacts/
│       └── workspace/
└── backups/
```

The runtime may use SQLite tables rather than separate files for these logical namespaces. Policies, audit records, approvals, package promotion and registry mutations are trusted-runtime-owned. Instances are provisioned on demand. Sharing verified immutable package bytes does not imply sharing memory or authority.

## 11. Human interface

Ship one compact interface: conversation, status, task progress, artefact preview, approval and emergency stop. A constrained declarative renderer supports text, forms, tables, charts and typed actions. It is the initial transfiguration engine. Future views include research, workflow, knowledge, commitments, skill management, experiments, governance and other workspaces when needed. No separate permanent applications or unreviewed generated JavaScript with host privileges.

## 12. Minimum delivery versus future state

The seed delivers a local Rust daemon, one on-demand Python worker, one desktop shell, one model adapter, durable storage, a narrow capability surface, controlled execution, verification and a registration mechanism. Include only enough lifecycle machinery to demonstrate actual growth, UI transfiguration and approved local propagation. No prebuilt domain specialists or agent fleet.

Future-state instructions preserve the full vision:
- Internet research and crawling, environment/resource discovery, skills/tools/MCP integrations, governed files and code generation/execution.
- Reasoning, planning, strategy, task extraction, orchestration, delegation, reminders, stakeholders, accepted commitments and follow-ups.
- Memory, evidence, correction, context engineering, experience, reflection, dreaming, knowledge synthesis, learning and performance optimisation.
- Voice, accessibility, multimodal interaction and optional companion surfaces.
- Dynamic domain interfaces, independent verification, longitudinal measurement, incident response, recovery and portability.
- Selectively inherited specialisations, multi-agent coordination when justified and governed recursive propagation.

The 27 previously described UI capabilities remain possible future views: Mission Control, Conversation, Objective Manager, Strategy Studio, Task Manager, Agent Observatory, Workflow Studio, Calendar, Commitment Manager, Stakeholder Manager, Knowledge Explorer, Memory Explorer, Research Studio, Artefact Workspace, File Explorer, Skill Marketplace, Tool Factory, Code Studio, Evolution Laboratory, Dream Journal, Reflection Journal, Performance Observatory, Resource Manager, Governance Centre, Approval Centre, Audit Explorer and System Administration. They are not initial shipping modules.

Future state is normative developmental guidance, not a guarantee of automatic achievement. Some capabilities require new trusted platform support, human engineering, additional permissions or external dependencies.

## 13. Acceptance gates

| Gate | Demonstration |
|---|---|
| Bootstrap | Clean install; compact UI; persistent identity and restart recovery |
| Execution | Complete authorised task with a verified artefact; deny out-of-scope actions |
| Growth | Acquire a previously absent capability using a generic acquisition mechanism; test, approve, activate and reuse after restart |
| Transfiguration | Render a novel task-specific interface with typed governed actions; reject invalid UI specifications |
| Evolution | Compare baseline and candidate on independent fixtures; reject failing candidate; recover a known-good version |
| Propagation | In a bounded local test, independently register a descendant, verify isolation, run a separate objective, authorise one further descendant, enforce quotas and stop all instances |
| Assurance | Demonstrate denial of unauthorised code, credentials, policy mutation, unapproved memory transfer and propagation; record evidence |

Measure actual installation size, idle CPU and RAM, task success, cost per successful outcome, reuse, latency, resource ceilings and governance test outcomes. Set platform-specific thresholds after a baseline measurement, not invented performance claims. These gates are proposed requirements, not passed tests.

## 14. Reference documents and limitations

- AAWDS v0.2, *A Layered Architectural Framework for AI Agent Systems*, supplied as `design framework(1).md`: §3–4 (architecture), §7 (selection), §8 (limits).
- TAGOF v1.4, *Enterprise AI Governance and Control Framework*, supplied as `framework.md`: §1.5, §2.2–2.4 and Part V (controls), Parts XI–XIII (implementation and validation).
- Supplied original Agent-DSI biological concept and previous AAWDS-aligned proposal (two pasted-text attachments).

This is a new separate DSI working specification and crosswalk. It does not overwrite the original frameworks, prove their completeness, certify TAGOF compliance or establish that Agent-DSI is implemented. The local single-owner deployment, local propagation test, declarative UI renderer and package-based evolution are proposed initial engineering decisions.

**Deliver the seed, encode the developmental instructions, enable governed growth.**
