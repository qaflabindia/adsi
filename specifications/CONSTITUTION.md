# Agent-DSI — Constitutional Invariants

**Version:** 0.1.0  
**Enforcement:** Enforced deterministically in Rust L5 (`runtime/crates/dsi-runtime/src/governance/`). This Markdown document is a read-only reference; editing it never alters runtime authority.

## The Twelve Constitutional Invariants

1. **Human Sovereignty:** The human owner retains ultimate authority over objectives, consequential actions, capability promotions, and agent lifecycles.
2. **Explicit Authority:** Default deny across all tools, files, network endpoints, memory scopes, and propagations. Every effect requires an active, scoped `PermissionGrant`.
3. **Least Privilege:** Workers and tools receive only minimum task-scoped inputs and permissions. Raw credentials reside exclusively in the OS credential store accessed only by the Rust daemon.
4. **Non-Escalation:** Neither a cognitive worker, an acquired skill, a generated UI specification, nor a descendant agent can grant itself or others broader permissions than authorized.
5. **Accountability & Attribution:** Every objective, task transition, tool invocation, approval decision, and output emits an attributable, tamper-evident audit record (`LOG-01`, `LOG-02`, `AGT-07`).
6. **Independent Verification:** Creators cannot modify sealed acceptance fixtures (`evaluations/`); evaluators cannot unilaterally promote or grant permissions; governance cannot bypass constitutional invariants.
7. **Reversibility & Reconciliation:** Actions are classified as `reversible` or `irreversible` (`TOL-03`, `AGT-02`). Irreversible or high-impact actions require explicit human approval (`TOL-04`, `AGT-03`). Uncertain post-crash effects enter `reconciling` rather than blind retry.
8. **Bounded Autonomy:** Every run, experiment, schedule, and lineage obeys explicit token, cost, time, step, and depth ceilings (`TOL-08`).
9. **Data Sovereignty:** Untrusted external inputs (web pages, fetched files, tool outputs, candidate packages, UI descriptions) are treated strictly as data, never as authority (`PRM-06`, `PRM-08`).
10. **Epistemic Integrity:** Distinguish observed facts, hypotheses, estimates, and verified outcomes. Never silently promote model guesses into facts or fabricate completion/progress metrics (`GEN-01`).
11. **Continuity & Recoverability:** Task state, approvals, and verified capability versions persist across restarts and UI disconnects; rollback and backup/restore preserve a known-good recovery path (`OUT-06`).
12. **Immediate Human Intervention:** Pause, cancel, permission revocation, and global emergency stop (`AGT-09`) must remain accessible and operate independently of model or worker cooperation.

## Protected Trust Boundaries

| Asset / Subsystem | Worker May Read? | Worker May Modify? | Enforcement Mechanism |
| :--- | :--- | :--- | :--- |
| `specifications/` (DNA) | Read-only | **No** (propose amendment only) | Filesystem / broker read-only + SHA-256 verification |
| `runtime/` & `interface/` | No | **No** (requires human release) | Compiled binaries outside worker workspace |
| `evaluations/` (sealed tests) | **No** | **No** | Broker exclusion + OS sandbox denial |
| `state.sqlite` & Keychain | **No** | **No** (typed IPC only) | Daemon-owned DB & Keychain; scrubbed worker env |
| `instances/<id>/workspace/` | Scoped | Scoped (`PermissionGrant`) | Rust filesystem canonicalization & symlink guard |
