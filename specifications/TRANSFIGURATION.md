# Agent-DSI — Interface Transfiguration Specification

**Version:** 0.1.0  
**Purpose:** Govern dynamic UI transformation from the compact capsule into task-specific workspaces and back.

## 1. Design Principle

The **Membrane** is the single permanent desktop shell (`interface/`). It adopts six core forms over one shared state model:
1. `compact` — Minimal bar/pill (status, quick prompt, active-task indicator, pending approval badge).
2. `conversation` — Streaming chat, attachments, source citations, stop control, history.
3. `task` — Objective, plan steps, deterministic progress, budget usage, pause/cancel/revoke.
4. `approval` — Exact action, target, payload, reversibility class, scope, expiry, approve/deny (always reachable even when collapsed).
5. `artefact` — Inspectable output preview (Markdown, table, chart, code, file link) and export.
6. `focused_tool` — Dynamic task-specific workspace rendered from `contracts/interface.schema.json`.

## 2. Bounded Declarative Renderer Rules

- **Data, Never Code:** The intelligence worker emits declarative JSON matching `contracts/interface.schema.json`. Arbitrary HTML, `<script>`, inline event handlers, or unreviewed JS are strictly forbidden and rejected by Rust L5 before reaching the UI.
- **Approved Primitive Vocabulary:** `text`, `status`, `key_value`, `form_input`, `table`, `chart`, `file_preview`, `action_button`.
- **Pre-Registered Action Bindings:** Every `action_button` / form submit `action_id` must bind to a registered Rust daemon operation (`TOL-01`) and passes full `IAM-01`/`AGT-01` authorization on invocation. A view **cannot** create permissions or bypass read-only authority.
- **Reversible Contraction:** When a task finishes or the user dismisses the workspace, transient UI state contracts cleanly back to `compact`, while any submitted decisions remain recorded in `state.sqlite` and audit logs.
