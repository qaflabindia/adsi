# Agent-DSI — Evolution Specification

**Version:** 0.1.0  
**Formal Transition:** $D_i(v) \xrightarrow{\text{verified evolution}} D_i(v+1)$ (identity $i$ preserved)  
**TAGOF Alignment:** `CHG-01` through `CHG-05`, `OUT-06`

## 1. Material Change Triggers (`CHG-01`)

Any addition or modification to:
- Active capability packages or tool bindings (`TOL-01`)
- System prompts, reasoning strategies, or DNA amendment proposals (`PRM-01`)
- AAWDS architecture profile coordinates (`architecture.json`)
- Retrieval corpora or model provider bindings

constitutes a **material change** and must pass through the Evolution Engine rather than ad hoc runtime mutation.

## 2. Capability Lifecycle States

`documented` -> `requested` -> `candidate` -> `tested` -> `approved` -> `active` -> `suspended` | `quarantined` | `retired`

Only verified evidence transitions a package forward. Failing candidates are immediately placed in `quarantined` and cannot be activated.

## 3. Evaluation & Promotion Gates (`CHG-02`–`CHG-04`)

1. **Gap & Baseline Declaration:** Identify current active version, expected improvement, regression tolerance, and preserved invariants.
2. **Independent Evaluation:** Rust evaluator runs candidate against ordinary, boundary, adversarial, and sealed holdout fixtures (`evaluations/`) inaccessible to the worker.
3. **Permission & Risk Diff (`CHG-02`):** Compute exact permission delta (`PermissionGrant` diff) and cost/latency delta.
4. **Owner Approval & System Card Update (`CHG-03`, `CHG-04`):** Present evidence bundle for explicit approval; bind immutable SHA-256 content hash upon promotion.

## 4. Post-Change Monitoring & Rollback (`CHG-05`, `OUT-06`)

- Track post-release error rate, cost per outcome, and regression checks.
- Rollback restores the prior active package hash and configuration without erasing audit or failure evidence.
