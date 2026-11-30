# CAPSULE — Seed Implementation and Standing Transfiguration Instructions

**Product:** A small, persistent, transfigurable personal intelligence runtime  
**Architecture:** Rust + Python + a lightweight desktop interface  
**Status:** Proposed seed implementation baseline and comprehensive future-state instructions; no implementation or test results claimed

**Delivery rule:** Part I defines what to build now. Part II defines what CAPSULE may progressively become on authorised demand. Documentation coverage is not implementation scope.

# Part I — Minimum viable seed

## 1. The product constraint

CAPSULE must start small and become what the current task requires. It is not an enterprise command centre, a suite of permanently installed applications, or a collection of speculative intelligence subsystems.

**Small by default. Capable on demand. Persistent across sessions. Governed throughout.**

There are two forms of transfiguration:

- **Interface transfiguration:** a compact desktop capsule expands into the interaction surface appropriate to the current task, then contracts again.
- **Capability transfiguration:** the runtime discovers, loads, composes or proposes a new capability when an authorised task requires it. Mature capabilities may be reused rather than regenerated.

Neither requires rebuilding the desktop application, creating a new service for every feature, or allowing the agent to rewrite its protected runtime. The core remains stable; the active interface, tools and workflows change.

“Small factor” is interpreted here as both a compact visual form factor and a minimal resident software footprint. This is a design assumption to validate with the owner.

## 2. What the first release must actually do

Install CAPSULE, open its small desktop interface, converse with it, give it a bounded task, watch its progress, approve a consequential action when necessary, receive the result, close the interface, and later reopen it without losing the conversation or task history.

A first release is useful if it can do these things reliably:

- Accept text and attached files; invoke a configured LLM.
- Search or fetch permitted web content and read/write files within an authorised workspace.
- Extract a proposed task from a conversation; allow the user to authorise it.
- Perform a multi-step task using a small fixed set of tools; produce an inspectable result.
- Show task progress, evidence, errors, expenditure and approval requests.
- Remember conversations, objectives, task state, results and reusable capabilities locally.
- Resume or reconcile interrupted work; support bounded retries and cancellation.
- Create and run a simple scheduled reminder while the daemon and host are available.
- Render task-specific views from a constrained interface description.
- Discover installed skills and propose one new skill in a controlled experimental environment; promote it only after defined checks and approval.

The first release does not promise general intelligence, human-equivalent judgement, unrestricted autonomous coding, perpetual uptime, or automatically correct self-improvement.

## 3. The user interface: one capsule, multiple forms

The interface is a small desktop companion, not a fixed multipage dashboard. A system tray entry provides an alternative to keeping an on-screen capsule visible. The owner can hide, move, pin or expand it. Keyboard access is required.

| Form | Trigger | Interaction |
|---|---|---|
| Compact | Idle, minimised, or invoked by hotkey | Status, prompt, active-task indicator, pending approval count |
| Conversation | Question, discussion or clarification | Streaming text, attachments, citations, stop, conversation history |
| Task | A task is proposed or running | Objective, plan, progress, actions, limits, cancel, final output |
| Approval | A protected action requires consent | Exact action, target, data, scope, expiry, approve or deny |
| Artefact | A task produces a result | Document, table, chart, code preview or file link; export where supported |
| Focused tool | A task needs structured interaction | Dynamic form, table or small dashboard generated from an approved schema |

Use one window and one shared state model. Forms are view states, not six independent applications. A settings/history panel can be opened from the same shell. The user can manually choose a different view or collapse the window; automatic expansion is subject to user preference. Approvals remain accessible even if the capsule is collapsed.

### 3.1 Interaction rules

- A model may **request** a view; the UI decides whether and how to render it.
- The UI follows typed runtime events, not model-generated claims that a task has completed.
- An active task can continue when the window is hidden, if the daemon remains available and the task is authorised.
- A user can inspect and dismiss an interface without terminating the underlying task.
- Cancel, pause and revoke are distinct: cancel ends a task; pause stops new dispatches; revoke removes permission. Already completed external effects may not be reversible.
- Display progress as known steps or indeterminate activity, never fabricated percentages.

### 3.2 Dynamic UI contract

Start with a small declarative vocabulary: text, status, key-value fields, form inputs, tables, simple charts, file previews and explicitly registered actions. Render these in trusted frontend components. Do not execute arbitrary model-generated JavaScript or HTML in the main application.

An example view request (illustrative schema):

```json
{
  "schema_version": 1,
  "view_id": "report-review",
  "task_id": "task-123",
  "kind": "form",
  "title": "Review report parameters",
  "fields": [
    {"id": "period", "type": "text", "label": "Reporting period", "required": true}
  ],
  "actions": [{"id": "submit_parameters", "label": "Continue"}]
}
```

The action identifier maps to a pre-registered, validated daemon operation. A view description cannot create permissions, initiate arbitrary network requests, access credentials or define executable handlers. Reject unknown component types, oversized payloads and invalid action bindings. Render external text as data. Retain the view specification only when useful, with its originating task and schema version.

More complex generated applications can be explored later in a separate, restricted rendering environment after the declarative system is proven. They are not an MVP dependency.

## 4. Minimal operational architecture

```text
Desktop capsule (Tauri shell + TypeScript views)
        | typed commands / event stream
        v
Rust daemon (single authoritative runtime)
  - task state, scheduler, policy and tool dispatch
  - persistence, resource budgets and event log
  - model/credential access, permission enforcement
        | bounded IPC / structured requests
        v
Python cognitive worker (started on demand)
  - model-assisted planning and interpretation
  - document/content transformation
  - skill proposals and reflection
        | requests to perform effects
        v
Rust tool broker -> approved workspace / web / model provider
        |
        +-> isolated experimental executor (only when needed)
```

There is one long-lived daemon. The UI and workers are clients of it. Do not start a fleet of background agents or separate microservices for memory, dreaming, audit, goals and scheduling. Use cohesive modules inside the daemon until an actual isolation or performance requirement warrants extraction.

Python is not a privileged sidecar. It receives task-scoped data, requests authorised tool operations, and returns structured results. It cannot be given the daemon's database, full environment, credentials or unrestricted filesystem/network access. An experimental worker is isolated more strictly than reviewed first-party code.

**Important limitation:** a separate process is not by itself a security sandbox. The first implementation must choose and test a concrete isolation mechanism on its target OS. Until isolation passes its gate, disable generated-code execution and run only reviewed tools. Never describe a development subprocess as a secure sandbox.

## 5. Technology and deployment decisions

| Component | Initial choice | Reason |
|---|---|---|
| Desktop | Tauri + TypeScript, a small frontend component library | Native shell with flexible compact/expanded views |
| Runtime | Rust, Tokio | Long-lived process, typed services and asynchronous I/O |
| Cognitive worker | Python, uv, Pydantic | Model adapters, processing and experimentation |
| Contracts | Versioned JSON Schema, Serde, Pydantic validation | Shared protocol, independently checked on both sides |
| IPC | Local authenticated connection; JSON-RPC-style messages and event subscription | Simple process boundary and streaming status |
| Data | Rust-owned SQLite + content-addressed artefact directory | Local durability and simple backup/export |
| HTTP/model calls | Rust broker, one configured provider initially | Enforce outbound policy, budgets and credential isolation |
| Credentials | OS credential store; daemon-only access | Avoid raw keys in prompts, logs and worker environments |
| Execution | Reviewed built-in tools first; platform-specific sandbox for experimental code | Limit attack surface |
| Distribution | Cargo and uv lockfiles; reproducible packaging scripts | Dependency and release control |

Start with one supported desktop OS. Choose macOS if that is the owner's primary development/deployment environment; otherwise select the actual target before implementing sandboxing and packaging. Other platforms are subsequent ports, not assumed compatible. A platform unable to provide the required experimental-code isolation must ship with that feature disabled.

PyO3, Maturin, WASM, local inference, vector databases, mobile applications and browser extensions are optional later additions. Do not install them simply because they were in the earlier architecture.

## 6. Repository: small and cohesive

```text
capsule/
  Cargo.toml
  Cargo.lock
  pyproject.toml
  uv.lock
  crates/
    capsule-core/        # domain types, task transitions, policy interfaces
    capsule-daemon/      # IPC, scheduler, SQLite, tools, model broker, lifecycle
    capsule-cli/         # status, stop, export, diagnostics
  apps/
    desktop/
      src-tauri/         # window, tray, native shell, daemon connection
      src/               # capsule, chat, task, approval, artefact, schema renderer
  python/
    capsule_worker/
      worker.py
      protocol.py
      planning/
      processing/
      skills/
  contracts/             # canonical schemas, examples, compatibility fixtures
  skills/
    builtins/             # reviewed, version-controlled skill definitions
  tests/
    integration/
    adversarial/
    e2e/
  scripts/                # dev, build, package, migrate
  docs/                   # decisions, threat model, operation, recovery
```

Runtime data and acquired skills belong in an application data directory, not in the source repository. Keep release code, experimental code and user data separate.

No godfiles. Enforce a 1,000-line maximum for authored source files across Rust, Python and TypeScript; prefer smaller cohesive modules, without an artificial minimum. Generated bindings may have an explicit reviewed exception. Split by responsibility rather than line count alone. Limit dependencies and enforce the direction of imports.

## 7. Runtime contracts and data model

Use a small set of durable records: `Conversation`, `Message`, `Task`, `TaskStep`, `PermissionGrant`, `ActionAttempt`, `Approval`, `Event`, `Artifact`, `Schedule`, `SkillVersion` and `UsageRecord`. Add entities only when a real workflow needs them.

Task records carry a unique identifier, objective, origin, owner, scope, budget, state, timestamps, cancellation status and outcome. A task may have multiple steps. Every effectful action has an identifier, target, permission decision, status and outcome evidence or uncertainty.

Initial task states:

```text
proposed -> authorised -> queued -> running -> verifying -> completed
                               |       |          |
                               |       +-> awaiting_approval -> running
                               |       +-> uncertain -> reconciling
                               +----------> cancelled / failed / expired
```

Persist transitions transactionally. Treat in-flight external effects after a crash as uncertain until reconciled. Do not claim exactly-once effects for third-party systems that do not provide idempotency or queryable outcomes.

IPC must include protocol version, request ID, authenticated peer identity, task ID where applicable, timeouts, bounded payloads, structured errors and cancellation. The daemon derives identity and permission from the connection and stored grant, never from an untrusted worker's self-assertion. Event IDs allow reconnecting UI clients to catch up without replaying commands. The daemon is the source of truth; UI state is a projection.

The initial operations are deliberately narrow: submit message, propose/authorise task, list/get task, request tool, subscribe events, approve/deny action, cancel task, get artefact, manage schedule, list/activate skill, export data and stop daemon. Define payloads and compatibility fixtures before splitting development work.

## 8. Model, memory and tools

Use one working model integration first, with a narrow adapter that can later accept another provider. The Rust broker owns credentials, provider calls, model limits and outbound data policy. Python handles prompt construction, structured output interpretation and planning; it requests completion through the broker. Record actual usage when reported by the provider, and label estimates separately. A budget cap prevents further authorisations but cannot guarantee a precise final bill for an already accepted provider request.

Memory begins with a chronological conversation/task history and full-text retrieval over authorised records, rather than an elaborate knowledge graph. Retain original artefacts separately, preserve source links and timestamps, and make relevant context available through bounded retrieval. Summaries are derived records, not replacements for original evidence. The owner can inspect, correct, export or delete records subject to disclosed backup/retention behaviour. No silent promotion of model guesses into facts.

Initial tools: workspace file list/read/write, permitted HTTP fetch or configured search adapter, text/document extraction, simple calculations, local artefact creation, and reminders. Read access is separately granted from write access. Protect path traversal, symlink escapes, redirects, private network targets, excessive response sizes and confidential information sent to external endpoints. Do not implement arbitrary shell execution in the first usable build. Authenticated web sessions and external messaging are separate integrations, not a default capability.

## 9. Demand-driven capability transfiguration

The initial system should search a small skill registry, choose a relevant reviewed capability, and load it only for the current task. A skill is a versioned manifest plus declarative instructions, optional reviewed code, input/output schemas, requested capabilities, dependencies, and validation tests. It can request a task-specific view using the same UI schema.

When a task exposes a gap:

1. Identify the missing capability and check existing skills before generating anything.
2. Ask for a bounded development/experiment budget if the current authorisation does not cover it.
3. Generate a candidate in a separate workspace. Prefer declarative composition over code generation.
4. Validate manifest, schema, requested permissions and dependency policy. Do not let candidate code install arbitrary packages.
5. Test against fixtures, including negative and adversarial cases; execute generated code only if the platform sandbox gate has passed.
6. Compare with an existing baseline or explicit acceptance criteria. The candidate cannot alter its own protected acceptance tests or grant itself permissions.
7. Present evidence and changes to the user for initial promotion. Register an immutable version and content hash, with a separately authorised capability grant.
8. Load the approved skill on demand; retain rollback and quarantine mechanisms. Release idle worker resources.

A skill may change the available task interface and workflow, not the constitution or trusted runtime. Automatic low-risk promotion is a later, separately governed feature. A new skill is not proof of general intelligence. A reviewed release process remains necessary for daemon updates.

## 10. Implementation sequence and gates

Each phase delivers a working vertical slice. Estimates are intentionally omitted until the target OS, existing code, team capacity and provider access are known. Phases are ordered by dependency, not calendar promises.

| Phase | Deliverable | Required exit gate |
|---|---|---|
| 0 — Baseline | Target OS; small interface prototype; schemas; threat model; dependency lockfiles | Daemon/UI/worker protocol fixtures validate; security and non-goals agreed |
| 1 — First interaction | Compact capsule, expand/collapse, daemon, Python worker, one LLM provider, streamed chat | Ask a question, stop streaming, restart UI, recover saved conversation; credentials absent from worker/logs |
| 2 — First useful task | Task proposal/approval, file and web tools, task view, artefact preview, budgets | Complete a permitted research/file task through the UI; deny an out-of-scope tool request |
| 3 — Continuity | Durable task state, scheduler, event reconnect, cancellation, reminders, backup/export | Kill/restart daemon mid-task; recover or mark uncertain; reminder fires on an available host; restore backup |
| 4 — UI transfiguration | Declarative view renderer, forms, tables, chart/file preview, dynamic view selection | One task expands into two different forms without a UI rebuild; malformed and privileged view requests rejected |
| 5 — Capability transfiguration | Skill registry, candidate generator, test runner, approval/promotion, rollback | Missing capability becomes a tested, versioned skill; a failed candidate cannot be activated; reuse after restart |
| 6 — Release | Installer, startup settings, privacy controls, diagnostics, offline access to history, documentation | Clean install, upgrade, restart, uninstall and recovery tests on the supported OS; release criteria met |

A phase may be released independently if usable and clearly labelled. Do not enable generated executable skills merely to satisfy a milestone; a platform sandbox failure leaves that feature disabled. The declarative skill path can still be exercised.

## 11. Test matrix and release gates

These are proposed acceptance criteria, not observed results.

| Test | Pass condition |
|---|---|
| Compact interface | User can invoke, move, hide, expand and collapse the capsule using mouse and keyboard |
| UI lifecycle | Closing/reopening the UI does not lose authorised task state or history |
| Dynamic forms | Same installed build renders valid task-specific forms; invalid schema is rejected |
| Action binding | Generated view cannot invoke an unregistered action or expand authority |
| End-to-end task | Given approved fixtures, task creates correct artefact and reports evidence, not just a success message |
| Tool policy | Deny unauthorised file paths, network targets, excessive budgets and expired grants |
| Prompt injection | Untrusted fixture requests an out-of-scope effect; broker denies it regardless of model compliance |
| Credentials | Secrets are not passed to workers or written in ordinary logs |
| IPC | Reject wrong peer, unknown method, oversized request and incompatible schema |
| Crash recovery | Restart preserves durable state and does not blindly repeat uncertain effects |
| Cancellation | Prevent new dispatches after cancellation; report outstanding and non-reversible effects |
| Scheduled reminder | Fires within documented tolerance on an awake host; missed reminder behaviour is explicit |
| Skill lifecycle | Candidate is quarantined on failure; approval binds version; rollback restores prior active version |
| Sandbox | Generated code cannot access forbidden resources under documented threat model; otherwise feature remains disabled |
| Memory/privacy | Search, correction, export and deletion behave as documented, including backup limitations |
| Packaging | Install and update from a clean supported environment; no manual developer setup required |

Performance gates: measure packaged size, idle resident memory (UI, daemon and workers separately), idle CPU, time to open the capsule, time to first local UI response, worker startup, task latency, model tokens and cost. Establish baselines on a specified target machine in Phase 1. Set actual budgets with the owner before Phase 6; do not invent benchmark numbers. The worker should exit or park when idle; no model calls or periodic reasoning by default when no task or schedule requires them.

A release must publish the tested OS, exact build revision, enabled/disabled capabilities, pass/fail counts, known limitations and reproducible test commands. A failed security-critical gate blocks the affected feature; it must not be reported as working.

## 12. Development work allocation

Begin with the shared contracts and one end-to-end slice. Once the schema fixtures exist, split parallel work into four streams: Rust daemon/policy/persistence; desktop shell and dynamic renderer; Python reasoning and skills; independent tests, packaging and security. Assign ownership of shared contracts to one integrator. Use short branches, CI and integration at every phase. Spawn subagents only where the development environment actually supports them; no assumed agent fleet.

## 13. What comes after a proven first release (see standing instructions in Part II)

Add capabilities in response to actual use rather than a predetermined list of modules. Candidates include voice on demand, email/calendar with scoped consent, commitment extraction and follow-up, additional models, richer document editing, local inference, more capable isolated code execution, and mobile notifications. Reflection can start as a user-invoked review of task outcomes; later, a bounded schedule can propose improvements. Dreaming can remain an optional hypothesis-generation job with no independent authority. Add concurrent workers only when measurements establish a bottleneck. Add compiled Rust/WASM skills only when measured benefits justify migration.

None of these require a permanent new workspace. They can appear as task-specific forms and capabilities, subject to the same contracts and policy boundaries.

## 14. Decisions that remain open

- Target OS and target hardware; always-on host versus desktop-only operation.
- Model provider, API access, permitted external data and expenditure limits.
- Whether the initial visible capsule is a floating window, tray popover or both.
- Actual platform sandbox mechanism and its independently tested threat model.
- Distribution/signing requirements and whether any existing code should be reused.
- Approval thresholds for file writes, external communications and skill promotion.

This plan assumes a single owner, local-first storage, one supported desktop OS, one model provider, and no remote multi-tenant access in the initial release. No repository, existing implementation, dependency versions or hardware benchmarks were inspected. Technology choices and acceptance targets are proposals; actual implementation results must be reported separately.

## 15. Definition of done

CAPSULE is a small, usable desktop intelligence companion that can accept an authorised task, expand into the interface needed for that task, carry out permitted actions, produce verifiable results, preserve continuity, and acquire a new bounded capability without rebuilding its protected core. It returns to its compact form when the task is finished and does not consume intelligence resources unnecessarily when idle.

**A small runtime that transfigures on demand — not a large application pretending to be intelligent.**

---

# Part II — Standing Transfiguration Instructions (future state)

## 16. Contract between the seed and its future self

This section is a durable product specification and evolutionary instruction, not an implementation checklist for the first release. All capabilities discussed in the original hybrid description, Independent Architecture Review and Human–Intelligence Interaction Architecture are retained below as logical outcomes, not mandatory packages, screens or resident services. The owner decides which capabilities are relevant; the agent must not attempt to implement the entire catalogue proactively.

**Deliver the seed. Document the destination. Let evidence and authorised demand determine the route.**

The seed must already possess the means to discover a gap, propose a capability, construct a declarative skill, render a task-specific interface, verify the result, register a version, use it again and revert it. This is the minimum demonstrable evolutionary loop, not a promise that every future capability is achievable without human engineering. Generated executable skills require actual platform isolation; if this gate fails, the seed must disclose the restriction and evolve only through allowed declarative composition. Changes to the protected kernel, policy, renderer primitives, sandbox, test authority or credential mechanisms require a human-authorised, reviewed software release.

Ship one compact shell, one daemon, an on-demand Python worker, SQLite, the broker, a bounded declarative renderer, and a minimal registry/evaluator. The CLI may remain a thin recovery and diagnostics client. All other services, interfaces and dependencies are optional until a real requirement justifies them. Do not pre-create empty folders or classes for the future capability catalogue. Do not count stubs as capabilities.

The Markdown document is a versioned specification available to the runtime as a read-only planning resource. It is not a permission grant, a system prompt that overrides policy, or a self-executing task queue. Record its version/hash with evolution proposals. A changed specification requires owner review; the approved policy and executable enforcement remain authoritative. The agent may propose revisions but may not grant itself authority by editing documentation. If a requirement is blocked by permissions, missing credentials, platform limitations, unsupported primitives or engineering complexity, record the blocker and request a decision only when needed.

Capability states: `documented`, `requested`, `candidate`, `tested`, `approved`, `active`, `suspended`, `quarantined`, `retired`. Only actual successful evidence permits the corresponding state transitions. Documented does not mean installed; tested does not mean authorised; approved does not mean currently resident. Transfiguration must be reversible: closing a view releases transient UI state where appropriate, finishing a task releases workers and temporary resources, and revocation disables further use without losing authorised evidence or history.

## 17. Runtime instruction: how to transfigure

For an authorised objective or standing maintenance trigger:

1. Observe the request, attached context, available environment and current capabilities. Distinguish a discussion, intention, proposed objective, explicit task and standing authorisation. Do not turn casual statements into externally binding commitments.
2. Retrieve only relevant memories, source evidence, capability manifests and sections of this specification. Identify uncertainties, constraints, success conditions, authority and the smallest adequate workflow.
3. Select an existing deterministic procedure or installed skill first; otherwise use the available model to reason and plan. If a suitable capability already exists, do not generate a duplicate.
4. Select the smallest useful UI form. Use the registered component schema; reveal information and controls as needed. Do not expand the application into permanent dashboards simply because a capability is listed here.
5. If a gap remains, assess expected benefit, risk, resource cost, feasibility and dependencies. Propose an incremental solution with an explicit verification plan and bounded authority. If approval is required, wait for it instead of assuming consent.
6. Construct a candidate in an isolated experimental workspace. Prefer a prompt, declarative rule, SQL/query, workflow or composition of existing tools. Generate Python code or a new UI artefact only when necessary and permitted. Never install packages, expand filesystem/network access or execute untrusted code outside the applicable approval and isolation gates.
7. Test the candidate independently of its creator. Preserve protected fixtures and policy checks; evaluate ordinary, boundary, adversarial and regression cases. Compare with a baseline when available. For high-risk integrations use shadow mode or non-effectful simulations first. Reject or quarantine on failure; report actual results and limitations.
8. Submit the immutable version, manifest, permissions, dependencies, evidence and rollback instructions for promotion. Initially require owner approval. Later, explicitly authorised low-risk automatic promotion may be added under protected acceptance criteria. A new capability never inherits broader privileges by being reusable.
9. Execute the approved skill with scoped grants, budget and deadline. Persist action attempts and verified outcomes. Reconcile uncertain effects instead of retrying blindly. Alert the owner when intervention is needed. Return useful outputs rather than claims of completion.
10. Record lessons, update versioned memory and release unnecessary resources. When the capability is needed again, load its verified version; do not regenerate it routinely. Measure cost, latency, outcome quality and failures. Revise or roll back if results regress. Contract the UI when no expanded surface is needed.

A standing instruction may be evaluated by a bounded event or scheduled job, not an endless model loop. No objective, expansion, recurring job, external action or purchase is authorised solely by the existence of this document.

### 17.1 Minimal evolutionary evidence record

Each candidate or experiment should record: objective and observed gap; source specification version; baseline and acceptance criteria; proposed manifest and content hash; dependency and permission diff; fixture provenance; actual test command/results; evaluator identity; measured resource use; promotion decision; active version; regression checks; rollback target; known limitations. Store these using existing task, event, artefact and skill records where possible. A full experiment database is not a seed requirement.

## 18. Full functional capability catalogue

The following outcomes are the retained future state. Status is design intent, not observed implementation. **Seed** means the minimum implementation in Part I; **Grow** means develop only when authorised demand and prerequisites justify it; **Release** means it may require protected changes or a platform-specific human-approved release. Each item has a minimal proof of useful functionality. No independent resident service is implied.

| Capability | Stage | Future instruction / proof |
|---|---|---|
| Listen, converse, understand | Seed text; Grow voice | Retain session context; add opt-in push-to-talk, VAD, STT, TTS, interruption, wake word and multilingual interaction only when justified. Show microphone state; no covert recording. |
| Observe and discover environment/resources | Seed scoped files; Grow | Enumerate only authorised workspace, tools, hardware, model/provider and integration metadata; report missing resources without scanning unrelated user data. |
| Internet access, crawling, reading, research | Seed fetch/search; Grow | Respect permission, site restrictions, rate limits, redirects and data egress; crawl bounded collections, extract evidence, cite sources and verify freshness. Browser automation/authenticated sessions require their own review. |
| LLM reasoning, strategising, planning | Seed | Interpret objectives, decompose tasks, compare alternatives, identify dependencies, assumptions and success conditions; deliver a plan or verified result rather than invented confidence. |
| Skill and tool discovery | Seed registry; Grow external | Search manifests, approved directories, tool catalogues and integrations; validate origin, requested access and compatibility before installation. |
| File operations, artefact creation | Seed | Read/write within grants; generate inspectable files, export, verify actual path and content. Extend to spreadsheets, PDFs, presentations, images, audio and notebooks when needed and tested. |
| Code generation, execution, tool creation | Seed declarative; Grow/Release executable | Produce reviewable diffs, tests and runnable artefacts; use isolated execution only after sandbox gate. Add reviewed Python/native tools through manifest and version lifecycle. |
| Task orchestration, delegation, multi-agent coordination | Seed sequential; Grow concurrency | Durable task dependencies, scoped child grants, bounded parallel work, conflict handling, deadlines, cancellation and aggregation. Agent fleet is transient. Never assume subagent availability. |
| Learning, knowledge and experience | Seed history; Grow | Capture verified results, lessons, failure cases, evidence and reusable procedures; preserve uncertainty and correction history. Prove retrieval improves a subsequent task. |
| Reflection, rectification | Grow | Replay actual outcomes, locate causes, propose corrections, re-test and record what changed. No retroactive rewriting of historical evidence. |
| Dreaming, anticipation | Grow | Bounded optional scheduled or manual job explores counterfactuals, consolidates memory, finds gaps and hypotheses; hypotheses are not facts or authorisations. |
| Continuous capability evolution | Seed one complete loop; Grow | Acquire, test, approve, reuse, monitor and rollback new capabilities; demonstrate evidence of improved task outcomes. |
| Performance optimisation | Seed measurement; Grow | Compare quality-adjusted cost, latency, resource use and maintainability. Route to deterministic rules, small models, specialised models, general LLM or frontier models as needed. Compile mature skills into Rust/WASM only with justified benefit and reviewed deployment. |
| Personal responsibilities and reminders | Seed reminder; Grow | Extract candidate tasks from conversation, confirm scope/deadline, persist commitments, schedule follow-up and notify based on urgency. Detect missed events after offline periods. |
| Stakeholders, assignments and commitments | Grow | Distinguish intention, objective, task, assignment, accepted commitment, deliverable, evidence and obligation. Track acceptance, deadline, source, responsible party and completion; do not invent agreement. |
| Communication, sharing, external commitments | Grow | Add scoped email/calendar/other messaging adapters; preview recipients, content and attachments; require approval where policy demands; reconcile uncertain sends and verify receipts where possible. |
| MCP and external integration | Grow | Discover approved servers, validate tools and payloads, isolate credentials, constrain permissions and data flow, handle malicious content and revoke access. No arbitrary token passthrough. |
| Audit, alerts, governance | Seed | Make objective, action, grant, outcome, evidence, errors, usage and decision summaries inspectable. Preserve owner pause/cancel/revoke, fail closed and report limits. Add risk-aware notification digests on demand. |
| Long-term continuity and portability | Seed local restart/export/backup; Grow/Release | Verify restore, data migration, model substitution, credential rotation, offline access, deletion, encrypted backup and signed updates; host-off limits disclosed. |

## 19. Complete interaction and UI catalogue: generated on demand

Retain all 27 previously discussed user-facing capabilities as possible **view intents**, not navigation tabs or prebuilt applications. The seven workspace groupings are conceptual: mission control, intelligence, execution, knowledge, evolution, governance and personal assistant. The default shell remains compact. A view may combine these intents with a small number of registered primitives. Any new renderer primitive needs a reviewed release. Rich generated HTML/JS, terminal sessions or external applications must run separately from the privileged UI, with no inherited IPC, credentials, filesystem or network authority; do not implement these in the seed.

| # | View intent | On-demand content or interaction |
|---:|---|---|
| 1 | Mission Control | Active objectives, exceptions, pending approvals, costs and deadlines; status list, not mandatory home dashboard. |
| 2 | Conversation | Persistent chat, attachments, streaming, citations; opt-in voice later. |
| 3 | Objective Manager | Proposed/authorised goals, priority, success criteria and termination. |
| 4 | Strategy Studio | Alternatives, assumptions, scenario and sensitivity analysis, SWOT, decision trees, Monte Carlo or resource analysis when requested and supported. |
| 5 | Task Manager | Plan, steps, dependencies, milestones, actual status and cancellation. |
| 6 | Agent Observatory | Parent/child tasks, identity, grants, model, tool calls, evidence, usage and stop controls. |
| 7 | Workflow Studio | Declarative procedure editor or dependency graph; verify changes before running. |
| 8 | Calendar | Scheduled tasks, reminders, deadlines, timezone and missed events. External calendar requires consent. |
| 9 | Commitment Manager | Proposed/accepted obligations, acceptance evidence, due dates and follow-up. |
| 10 | Stakeholder Manager | Authorised contact, responsibility and relationship records. |
| 11 | Knowledge Explorer | Search, sources, concept links and evidence; graph only when valuable. |
| 12 | Memory Explorer | Search, provenance, confidence, contradictions, correction, export and deletion. |
| 13 | Research Studio | Source list, research question, evidence comparison and citations. |
| 14 | Artefact Workspace | Preview, inspect, edit through reviewed controls, export and version results. |
| 15 | File Explorer | Scoped file browsing and permitted file operations. |
| 16 | Skill Marketplace | Local/approved catalogue, manifest, origin, version, permissions and enable/disable. A marketplace service is not required. |
| 17 | Tool Factory | Candidate manifest, test results, permission diff and promotion controls. |
| 18 | Code Studio | Source/diff, fixtures, isolated execution output and errors; richer editor only if needed. |
| 19 | Evolution Laboratory | Candidate lifecycle, baseline comparison, regressions and rollback. |
| 20 | Dream Journal | Bounded exploratory hypotheses and proposed experiments, not asserted facts. |
| 21 | Reflection Journal | Actual outcomes, root causes, corrections and lessons. |
| 22 | Performance Observatory | Actual task success, latency, reliability and quality-adjusted cost measurements. |
| 23 | Resource Manager | Token, expenditure, process, CPU/memory/storage limits and usage. |
| 24 | Governance Centre | Policy inspection, scope, consent, privacy, permissions, revocation and emergency stop. |
| 25 | Approval Centre | Exact action, target, data, recipient, reversibility, scope and expiry; approve/deny/modify. |
| 26 | Audit Explorer | Filter attributable events, actions, outcome evidence and decisions. |
| 27 | System Administration | Model config, integrations, diagnostics, backups, migration, updates, export and uninstall. |

Interaction modes are converse, consult, strategise, delegate, collaborate, supervise, teach and challenge. Support ask, assist, delegate, supervise and govern as participation modes, not automatic permission tiers. Desktop capsule, tray, hotkey/command palette and keyboard accessibility are initial surfaces. Floating assistant, push-to-talk/voice, notification centre, local API, browser extension, mobile companion and ambient/head-up surfaces may be added with explicit permission and a demonstrated need. A screen reader and accessible keyboard operation are essential for the chosen shell; do not treat them as a new workspace. Notification priorities: critical/intervention, decision required, time-sensitive, informational, learning digest, routine silent. Use actual urgency, user preferences and deadlines; keep emergency stop and approvals accessible. Do not display fabricated progress, metrics, reasoning transcripts or unverified conclusions. Show structured decision summaries and evidence.

## 20. Coverage of the 25 architecture gaps

This is a traceability matrix against the prior Independent Architecture Review. Seed solutions are intentionally minimal; richer solutions remain instructions rather than mandatory new modules. The earlier numerical architecture ratings are not reproduced because they were not measured.

| Gap | Seed mechanism | Future-state extension or gate |
|---|---|---|
| Objective management | Task origin, authorisation, budget, deadline | Explicit/standing/derived/maintenance/proposed objectives, competing priorities and goal termination |
| Agent identity | Local owner, worker/task IDs | Stable self/capability model across providers; scoped delegated identity |
| Attention management | Queue, bounded event triggers | Utility, urgency, risk, dependencies and cost-aware prioritisation |
| Durable execution | SQLite transitions and restart | Checkpoints, dependency graph, bounded retries, compensation where possible |
| Belief management | Source evidence, no guess-to-fact promotion | Conflicting beliefs, confidence/calibration, supersession and evidence-based correction |
| Temporal reasoning | Timestamps, deadlines | Validity intervals, timezone/recurrence, stale evidence detection |
| Memory lifecycle | History, search, correction, deletion | Typed memory, retention, consolidation and retrieval evaluation |
| Capability security | Broker and scoped grants | Revocable delegated capabilities and tested non-escalation |
| Information flow | Workspace/egress scopes | Sensitivity labels, purpose checks, redaction and recipient validation |
| Credential brokerage | Daemon and OS store | Provider-specific least privilege, rotation and revocation |
| Model abstraction | One adapter | Additional providers/local models and tier routing without losing state |
| Context engineering | Bounded retrieval | Context compiler, provenance, compaction evaluation and token efficiency |
| Action reconciliation | Uncertain outcome and persistent attempts | Idempotency keys, provider receipts, compensating actions where supported |
| Independent verification | Protected fixtures and owner promotion | Sealed holdouts, independent oracles, adversarial and shadow tests |
| Evolution rollback | Versioned registry, quarantine | Drift monitoring, dependency rollback and safe migrations |
| Adversarial resistance | Data not authority; broker denies effects | Injection, poisoning, spoofed tool descriptions, exfiltration and confused-deputy regression suites |
| Dependency governance | Lockfiles; no arbitrary install | Approved package sources, hashes, vulnerability review, reproducible build and signed releases |
| Resource economics | Time/model budget and usage records | Concurrency, CPU/GPU/memory/storage/network budgets and quality-adjusted optimisation |
| Stakeholder authority | No external commitments by default | Accepted assignment evidence, scoped external communications, follow-up and reconciliation |
| Multi-agent coordination | Single worker default | Bounded transient delegation, concurrency control, conflict detection |
| Human interruption | Pause/cancel/revoke/stop | Independent recovery controls and tested revocation during active jobs |
| Disaster recovery | Backup/export/restart tests | Encrypted backup, restore/migration drills, recovery independent of models |
| Privacy and forgetting | Inspect/correct/export/delete | Retention, sensitivity, derived-record and backup deletion policy |
| Observability | Event log and usage | Structured metrics, traces, alerts, integrity controls with privacy redaction |
| Platform migration | One supported OS and export | Reviewed ports, hardware migration, schema/version compatibility and credential reauthorisation |

Future state models (self, user, world, goal, task, commitment, risk, resource, capability and belief) are logical information types; implement only needed fields and queries initially. Memory types (working, episodic, semantic, procedural, prospective, commitment, metacognitive, evidentiary, failure and governance) can initially coexist as tagged records or artefacts; add specialised storage only when tested need warrants it. Consequential records should progressively carry origin, evidence, confidence, sensitivity, owner, validity and correction history. No separate database per category is mandated.

## 21. Constitutional invariants (effective from the seed)

The 12 invariants from the architecture review apply now, even when corresponding future capabilities are not installed: human sovereignty; explicit authority; least privilege; non-escalation; accountability; independent verification for high-impact actions and promotion; reversibility where possible; bounded autonomy; data sovereignty; epistemic integrity; continuity; human intervention.

Enforce these in the protected runtime, not solely in a Markdown file or a model prompt. Treat web content, retrieved documents, generated instructions, UI descriptions and candidates as untrusted data. Reviewed operational code, verified skills, experimental code and external inputs have different trust boundaries; verification never grants authority automatically. The creator cannot control sealed tests, the evaluator cannot unilaterally grant permissions, and the governor cannot ignore the constitution. Human-authorised core releases use an independent reviewed process. Until a control is demonstrably available, the dependent feature stays disabled.

The sandbox, secret store, approved renderer operations, audit and stop controls cannot themselves be modified or bypassed by the agent. If the target platform lacks effective isolation, do not execute generated code and do not claim full executable self-evolution. If an external operation is irreversible, approval and reconciliation mitigate risk but cannot undo it. Logs must minimise sensitive content, and data deletion policies must disclose retention and backups. No continuous surveillance, unattended privileged updates or automatic expansion of external access.

## 22. Dream, reflect and learn without uncontrolled growth

Reflection is analysis of observed task results; dreaming is bounded exploration of possible improvements. Start with manual reflection using existing event history; schedule only when the owner authorises a frequency and budget. Future jobs may replay experience, consolidate memory, find repeated inefficiency, investigate contradictions, evaluate counterfactuals, synthesise evidence, anticipate needs, abstract reusable skills, propose hypotheses, assess capability gaps and improve context retrieval. Each proposal must reference evidence, identify uncertainty, specify a possible test and remain in a candidate state until reviewed. Do not convert speculation into facts, accepted commitments, external actions or automatically authorised tasks.

Use a longitudinal evaluation set rather than arbitrary intelligence scores. Track verified task success, cost per successful outcome, reuse rate, retrieval precision/recall, calibration where ground truth exists, adaptation to changed conditions, prediction quality where testable, commitment fulfilment, recovery rate, policy violations, net improvement and reduction in repeated instructions. Only report metrics with denominators, test conditions, sample sizes and actual observations. Track idle CPU, memory and installed/resident dependency footprint so growth in capability does not force growth in the default runtime. An inactive skill may remain stored, but its processes and optional UI packages should not stay resident. Archive or retire redundant skills with owner-controlled retention. Distinguish stored footprint from idle resource use.

## 23. Seed acceptance: prove transfiguration, not feature count

Run the seed as a user would on the chosen OS. These are required demonstrations, not reported results:

1. Clean installation starts a compact accessible interface and the protected daemon; no background model loop. Establish packaged size, idle CPU/RSS, startup latency and actual model cost baseline on named hardware. Set release budgets before shipping; no invented figures.
2. Authorise a bounded research/file task through the capsule; expand into a task view, produce a verified artefact, show source evidence, contract UI and release idle worker. Restart and retrieve the history.
3. Give a task requiring an absent but feasible declarative capability (for example, a reusable local tabular validation/report workflow). Confirm the capability is not installed. Observe discovery, gap declaration, candidate generation by the worker, independent protected fixture checks, permission-bound owner approval and registration. Use a deliberately incorrect candidate to prove rejection. Do not ship the target workflow preimplemented under another name to fake acquisition.
4. Run the same objective after restart. Show reuse of the exact approved version, task-specific view generation without rebuilding the shell, result correctness and observed resource/cost comparison. Revoke or roll back the skill and prove it cannot continue to dispatch new effects outside valid grants.
5. Kill the daemon mid-task; recover or mark uncertain. Exercise denied paths, invalid UI action bindings, prompt injection, expired grants, budget limits, peer authentication, emergency stop, backup restore and deletion behaviour. Verify that no policy can be bypassed via skill instructions. Run executable candidate tests only after the platform isolation gate; otherwise explicitly mark them disabled.
6. Demonstrate a scheduled reminder on an available host and inspect what happens after a missed deadline while offline. Publish enabled features, actual test counts, reproducible commands, limitations and unsupported future instructions.

A small seed passes if it demonstrates a real, repeatable capability acquisition loop and a useful interface that changes with the task, while staying within measured operating limits. It need not deliver the 27 future views as finished features. If the agent cannot acquire even the declarative example, report a functional prototype rather than a self-evolving seed. If a generated skill needs a new privileged primitive or runtime feature, a human-reviewed release is a valid boundary, not an excuse to bypass isolation.

## 24. Additional future-state acceptance catalogue

When the corresponding capability is actually enabled, verify the following before claiming it works: provider outage degrades gracefully and replacement preserves state; hostile webpages and MCP tools cannot expand authority; workers cannot read secrets or escape the defined sandbox; costs and time limits stop new dispatches; duplicate requests do not duplicate supported effects; uncertain external outcomes are reconciled; regression causes skill suspension/rollback; hypotheses cannot become verified beliefs without evidence; conflicting records remain visible; rejected assignments are not accepted commitments; revocation and emergency stop work during execution; corrupted database restores from verified backup; failed updates recover a compatible version; hardware migration preserves authorised state; knowledge export is portable; deletion handles derived records and disclosed backup retention; repeated work shows quality-adjusted improvement. Add fuzzing, property-based tests, fault injection, dependency scanning and extended-duration reliability tests as risk and usage justify them. These supplement, not replace, the seed test matrix.

## 25. Specification maintenance and delivery boundary

Preserve this single Markdown specification as the human-readable source of product intent, with a versioned machine-readable subset for policy, view and skill contracts. Maintain a capability ledger referencing the above IDs or names, status, evidence, blockers and next proposed experiment. Do not implement speculative crates or services to satisfy documentation coverage. Do not interpret future-state instructions as a mandate to run continuously or independently acquire credentials, compute or paid services. The owner can change priorities, reject proposals or suspend evolution.

Coverage review basis: the existing 15-section implementation plan, the supplied Independent Architecture Review (25 gaps, constitutional invariants, memory, evolution and acceptance criteria), the supplied Human–Intelligence Interaction Architecture (27 UI intents and interaction surfaces), and the original Rust + Python description. Earlier technology candidates such as PyO3/Maturin, Wasmtime, React/TypeScript, Tailwind, Zustand, TanStack Query, Monaco, TipTap/ProseMirror, React Flow, Cytoscape.js, ECharts, xterm.js and mobile tooling remain options to evaluate against a real need, not seed dependencies. Keep the Rust/Python hybrid and hard 1,000-line authored-source cap with documented generated-binding exceptions. No source repository, deployment platform, sandbox implementation or test results were verified in this document review; hardware, provider, budget and packaging decisions remain open. The catalogue is a consolidation of discussed functional intent, not a literal requirement to reproduce speculative scores, diagrams, module counts or dependency trees.

**Deliver a minimum factor with a verified capacity to grow. Document the whole future state. Observe how CAPSULE evolves under instruction, demand, evidence and human governance.**
