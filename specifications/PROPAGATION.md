# Agent-DSI — Banyan Propagation Specification

**Version:** 0.1.0  
**Formal Transition:** $S_i^{(v)} \xrightarrow{\text{authorised propagation}} S_j^{(0)}$ ($i \neq j$)  
**TAGOF Alignment:** `AGT-06`, `AGT-07`, `AGT-08`, `AGT-09`

## 1. Distinction: Branching vs. Delegation vs. Propagation

- **Branching:** Adding a verified domain capability inside existing agent $i$.
- **Delegation:** Spawning a task-bound L4 subagent within a workflow.
- **Propagation:** Provisioning a persistent, separately governed descendant agent $j$ with its own identity, AAWDS configuration, memory, permissions, and lifecycle.

## 2. Selective Inheritance Policy

| Inherit or Reference | Initialise Separately (Never Inherit Implicitly) |
| :--- | :--- |
| Constitutional baseline (`CONSTITUTION.md`) | Unique `agent_id` & owner assignment |
| Versioned DNA specification (`MANIFEST.json`) | Independent objectives & schedule |
| Verified runtime binary | Newly issued bounded `PermissionGrant`s (`AGT-08`) |
| Explicitly selected verified package hashes | OS Keychain credentials (`AGT-06` — zero copying) |
| Explicitly selected strategies / workflows | Private `state.sqlite`, history & audit scope |
| Explicitly authorised non-sensitive knowledge | Aggregate resource budget & `max_depth` quota |
| Lineage provenance (`parent_id`, `depth`) | Further propagation authority (must be explicitly granted) |

## 3. Bounded Recursive Provisioning Invariants

- **Local Registered Instances Only:** Seed propagation provisions locally managed instances in `registry.sqlite`; no unreviewed network replication.
- **Fail-Closed Depth & Budget Caps:** Every descendant verifies `depth <= max_depth` and `allocated_budget <= remaining_lineage_budget`.
- **Parent Independence:** Descendant $j$ must execute objectives and evolve even when parent $i$ is stopped.
- **Non-Cooperative Termination (`AGT-09`):** Owner revocation or emergency halt terminates any descendant or subtree immediately without requiring agent cooperation.
