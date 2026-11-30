# Agent-DSI — Transmutation Specification

**Version:** 0.1.0  
**Purpose:** Govern the conversion of ad hoc reasoning procedures into reusable, verified, versioned capability packages.

## 1. Definition

Transmutation turns a reasoned solution into an immutable, inspectable capability package with explicit input/output schemas, declared resource assumptions, permission requirements, and independent verification tests.

`LLM Reasoning -> Declarative Rule / Query / Workflow -> Verified Package -> Optional Compiled Optimisation (only when justified)`

## 2. Resolution Priority (Reuse Before Synthesis)

When facing an objective:
1. Search active verified capabilities in the instance and shared package registry.
2. Compose existing verified L1 primitives or declarative skills if sufficient.
3. Propose candidate synthesis **only** when a verified capability gap exists and bounded experimentation budget is authorized.

## 3. Candidate Package Contract

Every candidate package submitted by the Strategy Layer must conform to `contracts/capability.schema.json`:
- `package_id`, `version` (semver), `content_hash` (computed and pinned by Rust on promotion)
- `kind`: `declarative_workflow` | `declarative_rule` | `python_sandboxed` (gated by OS sandbox status)
- `input_schema` and `output_schema` (JSON Schema)
- `requested_permissions`: minimal L1 scopes required (no wildcards)
- `self_tests`: ordinary and boundary fixtures (supplemented by sealed tests in `evaluations/`)

## 4. Platform Sandbox Gate

- Declarative capabilities (structured rules, transforms, tool compositions, SQL/queries) execute inside the Rust runtime's deterministic interpreters and do not require arbitrary code execution.
- Generated executable Python code **must remain disabled (`executable_skills_enabled = false`)** unless the platform OS sandbox gate (macOS Seatbelt / container isolation) passes all adversarial escape tests in Phase 5.
