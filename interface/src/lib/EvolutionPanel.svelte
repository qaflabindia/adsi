<script lang="ts">
  import type { SandboxGateReport, SkillRow } from "./daemonClient";

  export let skills: SkillRow[] = [];
  export let sandbox: SandboxGateReport | null = null;
  export let brainUnlocked = false;
  export let statusNote = "";
  export let onCheckSandbox: () => void;
  export let onProposeSkill: (objective: string) => void;
  export let onEvaluateSkill: (packageId: string, version: string, suiteId: string) => void;
  export let onPromoteSkill: (packageId: string, version: string) => void;
  export let onRollbackSkill: (packageId: string) => void;

  let gapObjective = "Reconcile warehouse SKU identifiers without dropping unmatched rows";
  let suiteId = "inventory_reconciliation_v1";

  function submitPropose(): void {
    if (!gapObjective.trim()) return;
    onProposeSkill(gapObjective.trim());
  }
</script>

<section class="evo-panel" aria-label="Evolution Laboratory">
  <div class="toolbar">
    <button type="button" on:click={onCheckSandbox}>Verify OS Sandbox Gate</button>
    {#if sandbox}
      <span class="sb-pill" class:ok={sandbox.passed}>
        {sandbox.mechanism}: {sandbox.passed ? "PASS" : "DISABLED"}
      </span>
    {/if}
  </div>

  {#if statusNote}
    <p class="note">{statusNote}</p>
  {/if}

  <form class="row" on:submit|preventDefault={submitPropose}>
    <input
      type="text"
      bind:value={gapObjective}
      placeholder="Describe capability gap..."
      aria-label="Capability gap objective"
    />
    <button type="submit" disabled={!brainUnlocked}>Synthesize Candidate</button>
  </form>

  <div class="row">
    <label for="suite-select">Sealed Suite:</label>
    <select id="suite-select" bind:value={suiteId}>
      <option value="inventory_reconciliation_v1">inventory_reconciliation_v1</option>
      <option value="inventory_reconciliation_v2">inventory_reconciliation_v2</option>
    </select>
  </div>

  {#if skills.length === 0}
    <p class="empty">No capabilities acquired yet (minimal seed).</p>
  {:else}
    {#each skills as s (`${s.package_id}@${s.version}`)}
      <article class="skill-card">
        <header>
          <strong>{s.package_id}@{s.version}</strong>
          <span class="state">{s.lifecycle_state}</span>
        </header>
        <p class="desc">{s.description}</p>
        <div class="meta">
          <span>Kind: {s.kind}</span>
          {#if s.content_hash}
            <span>SHA-256: {s.content_hash.slice(0, 12)}…</span>
          {/if}
        </div>
        <footer class="actions">
          {#if s.lifecycle_state === "candidate"}
            <button
              type="button"
              disabled={!brainUnlocked}
              on:click={() => onEvaluateSkill(s.package_id, s.version, suiteId)}
            >
              Evaluate Sealed Suite
            </button>
          {/if}
          {#if s.lifecycle_state === "tested"}
            <button
              type="button"
              disabled={!brainUnlocked}
              on:click={() => onPromoteSkill(s.package_id, s.version)}
            >
              Approve & Promote
            </button>
          {/if}
          {#if s.lifecycle_state === "active" && s.supersedes_version}
            <button type="button" class="danger" on:click={() => onRollbackSkill(s.package_id)}>
              Rollback to {s.supersedes_version}
            </button>
          {/if}
        </footer>
      </article>
    {/each}
  {/if}
</section>

<style>
  .evo-panel {
    display: flex;
    flex-direction: column;
    gap: 0.55rem;
  }
  .toolbar,
  .row,
  .actions {
    display: flex;
    align-items: center;
    gap: 0.45rem;
    flex-wrap: wrap;
  }
  .row input {
    flex: 1;
    padding: 0.35rem 0.5rem;
    border-radius: 6px;
    border: 1px solid #334155;
    background: #020617;
    color: #f8fafc;
  }
  .sb-pill {
    font-size: 0.74rem;
    padding: 0.15rem 0.5rem;
    border-radius: 999px;
    background: #450a0a;
    color: #fca5a5;
  }
  .sb-pill.ok {
    background: #052e16;
    color: #86efac;
  }
  .skill-card {
    padding: 0.6rem;
    border: 1px solid #1e293b;
    border-radius: 6px;
    background: #0f172a;
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }
  .skill-card header {
    display: flex;
    justify-content: space-between;
    font-size: 0.84rem;
  }
  .state {
    font-size: 0.72rem;
    padding: 0.1rem 0.45rem;
    border-radius: 999px;
    background: #1e293b;
    color: #93c5fd;
  }
  .desc,
  .meta,
  .empty,
  .note {
    margin: 0;
    font-size: 0.78rem;
    color: #94a3b8;
  }
  .note {
    color: #86efac;
  }
  .actions {
    justify-content: flex-end;
  }
</style>
