# Agent-DSI Threat Model & Platform Isolation Baseline

**Target Platform (Phase 0–7):** macOS (Apple Silicon / Intel)  
**Deployment Assumption:** Single owner, local-first storage, single daemon authority, on-demand isolated Python worker.

## 1. Trust Boundaries

| Boundary | Trusted Owner | Untrusted / Constrained Party | Enforcement |
| :--- | :--- | :--- | :--- |
| **OS Keychain & Credentials** | Rust `dsi-runtime` | Python worker, Svelte UI, external tools | Keychain accessed only by Rust; worker env scrubbed (`env_clear`); redaction filter on logs/IPC |
| **SQLite State & Audit Log** | Rust `dsi-runtime` | Python worker, Svelte UI | No direct DB path/handle exposed to worker or UI; typed JSON-RPC only |
| **DNA Instructions (`specifications/*.md`)** | Owner-signed release | Python worker (read-only) | SHA-256 verified against `MANIFEST.json` on germination; worker cannot modify |
| **Sealed Evaluations (`evaluations/`)** | Protected test suite | Candidate skills & Python worker | Excluded from worker workspace & sandbox read rules |
| **UI Membrane (`interface/`)** | Trusted Svelte components | Model-emitted `ViewSpec` JSON | Strict schema allowlist (`contracts/interface.schema.json`); no HTML/JS execution; pre-registered actions only |

## 2. Primary Threats & Mitigations

1. **Prompt & Indirect Prompt Injection (`PRM-06`, `PRM-08`):** Web pages, retrieved documents, and tool outputs are tagged as untrusted data. Tool calls require explicit `PermissionGrant` and L5 pre-execution parameter validation (`TOL-06`).
2. **Path Traversal & Symlink Escape:** Workspace file operations canonicalize targets and reject escapes outside `instances/<id>/workspace/`.
3. **SSRF & Data Exfiltration:** Outbound HTTP broker blocks private/loopback/link-local IPs, validates redirects, enforces domain allowlists, and caps response bytes.
4. **Brain-Key Leakage or Premature Self-Modification:** Until a verified LLM API key is acquired (`BrainAcquired`), Transmutation and Transfiguration remain locked (`DormantNoBrain`). API keys never enter `.md` files, prompts, IPC payloads, or logs.
5. **Untrusted Generated Code Execution:** A plain Python subprocess is **not** a security boundary. On macOS, executable candidate skills remain disabled (`executable_skills_enabled = false`) until a concrete macOS Seatbelt (`sandbox-exec`) profile passes adversarial escape tests in Phase 5.
6. **Privilege Escalation Across Banyan Descendants (`AGT-06`, `AGT-08`):** Descendants never inherit credentials or parent private memory, and cannot exceed `max_depth` or remaining aggregate lineage budget.
