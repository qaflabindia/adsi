# CAPSULE — Realistic Implementation Plan

**Product:** A small, persistent, transfigurable personal intelligence runtime  
**Architecture:** Rust + Python + a lightweight desktop interface  
**Status:** Proposed implementation baseline; no implementation or test results claimed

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

## 13. What comes after a proven first release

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
