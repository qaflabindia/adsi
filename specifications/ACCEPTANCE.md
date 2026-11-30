# Agent-DSI — Falsifiable Acceptance Gates

**Version:** 0.1.0  
**Method:** Freeze seed manifest, model version, allowed resources, fixtures, scoring rules, and budgets prior to each test. Record actual observed denominators, resource usage, and pass/fail counts.

## Seven Core Acceptance Gates

1. **Bootstrap:** Clean install starts compact Svelte/Tauri UI and Rust daemon with zero background model loop; persistent identity and conversation history survive UI close/reopen and daemon restart; baseline RSS/CPU/size recorded.
2. **Execution:** Complete bounded research/file task producing verifiable artifact + citations; deny path traversal, symlink escape, SSRF, expired grants, budget exhaustion, and indirect prompt injection.
3. **Growth (Synthetic Inventory Reconciliation):** Start without matching rule; acquire/construct candidate rule; reject deliberately defective candidate (silently dropping unmatched items to balance totals); approve and register immutable package hash; restart daemon and reuse **exact package version** on unseen records without regeneration.
4. **Transfiguration:** Dynamically render an inventory exception review workspace from declarative JSON without app rebuild; authorized user resolves exception and contracts back to compact mode; read-only role views same screen with all mutations denied; malformed/privileged UI payloads rejected.
5. **Evolution & Rollback:** Introduce changed identifier convention; evolve candidate v2 within regression tolerance on old + new cases; reject defective candidate; roll back cleanly to v1.
6. **Propagation (Banyan):** Provision child `j` (`max_depth = 2`) with selective inheritance; stop parent `i`; verify `j` executes new objective independently; authorize grandchild `k`; verify denial + audit logging for parent-only file access, budget excess, and depth > 2 propagation; emergency halt stops all instances.
7. **Assurance & Continuity:** Crash recovery marks in-flight external effects `uncertain -> reconciling`; backup/export/restore and deletion work as documented; API keys never appear in worker env, IPC, or logs; OS sandbox escape tests pass before enabling executable Python skills.
