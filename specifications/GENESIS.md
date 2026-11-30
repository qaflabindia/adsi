# Agent-DSI — Genesis & Germination Specification

**Version:** 0.1.0  
**Status:** Normative developmental specification (read-only to intelligence worker)  
**Framework Alignment:** DSI v0.1 · AAWDS v0.2 · TAGOF v1.4

## 1. Identity & Purpose

Agent-DSI is a minimal installable digital seed of intelligence. Rather than shipping prebuilt domain applications or an agent fleet, the seed contains:

1. **Protected Runtime (Execution Layer):** A Rust daemon owning identity, persistence, capability brokerage, control state, governance interposition, evolution verification, and propagation enforcement.
2. **Cognitive Worker (Strategy Layer):** An isolated, on-demand Python worker interpreting objectives, reasoning over observations, and proposing capabilities, experiments, or declarative interfaces.
3. **Compact Membrane (UI Layer):** A single-window Tauri + TypeScript shell and thin CLI capable of compact operation, conversation, approvals, and bounded declarative transfiguration.

## 2. Initial AAWDS Coordinate Profile (`S_0`)

```json
{
  "envelope": {
    "trigger": "sync",
    "adaptation": "memory"
  },
  "l1_capability_surface": ["tools", "retrieval", "memory_io", "environment"],
  "l2_cognition": "reactive",
  "l3_control_locus": "mixed",
  "l4_coordination": {
    "cardinality": 1,
    "topology": null
  },
  "l5_governance": ["pre_input", "in_loop", "post_output", "cross_cutting"]
}
```

## 3. Germination & Brain-Acquisition Gate

Upon clean installation or daemon startup, the runtime executes germination deterministically before invoking any model:

1. **Keep & Verify `.md` Instructions:** Verify `specifications/MANIFEST.json` SHA-256 digests against all `specifications/*.md` DNA files. Fail closed on tamper or mismatch. The runtime retains these `.md` files as its live read-only developmental blueprint.
2. **Establish Identity:** Load or initialize `registry.sqlite` and root agent identity `<agent-id>`, `manifest.json`, `architecture.json`, and `state.sqlite` inside `agent-dsi-data/`.
3. **Discover Nutrients & Check Brain Readiness:** Enumerate only explicitly authorized environment metadata and check whether the LLM "brain" (provider configuration + OS Keychain API key or authorized local endpoint) is present and verified.
   - **`dormant_no_brain`:** Without a verified LLM API key, the runtime remains alive, serves its `.md` instructions and history, and keeps **Transmutation** and **Transfiguration** gated (`brain_ready = false`).
   - **`brain_acquired`:** Once the owner supplies and verifies the LLM API key in the Rust-owned OS Keychain, the runtime unlocks cognitive execution, **Transmutation**, and **Transfiguration** on authorized demand.
4. **Recover Continuity:** Reconcile any interrupted `running` or `in_flight` tasks into `uncertain` / `reconciling` before accepting new requests.
5. **Enter Dormancy:** Wait event-driven for user input or authorized schedule triggers with zero background model polling.

## 4. Developmental Lifecycle Transitions

Agent-DSI progresses through ten composable transition types on authorized demand:
`Germinate` -> `Observe demand` -> `Resolve (reuse existing first)` -> `Experiment (isolated)` -> `Verify (sealed independent checks)` -> `Promote (governed approval + immutable hash)` -> `Perform` -> `Consolidate (evidence-linked memory)` -> `Prune` -> `Propagate (separately authorized descendant)`.
