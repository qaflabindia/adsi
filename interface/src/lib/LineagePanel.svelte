<script lang="ts">
  import type { InstanceRow } from "./daemonClient";

  export let instances: InstanceRow[] = [];
  export let brainUnlocked = false;
  export let note = "";
  export let onPropagate: (childId: string, budgetUsd: number) => void;
  export let onHalt: (agentId: string) => void;

  let childId = "agent-wh-b-01";
  let budgetUsd = 2.0;

  function submitPropagate(): void {
    if (!childId.trim()) return;
    onPropagate(childId.trim(), Number(budgetUsd) || 1.0);
  }
</script>

<section class="lineage-panel" aria-label="Banyan Lineage Manager">
  {#if note}
    <p class="note">{note}</p>
  {/if}

  <form class="row" on:submit|preventDefault={submitPropagate}>
    <input type="text" bind:value={childId} placeholder="Child agent ID..." aria-label="Child agent ID" />
    <input type="number" bind:value={budgetUsd} step="0.5" min="0.5" style="width:90px" aria-label="Budget USD" />
    <button type="submit" disabled={!brainUnlocked}>Propagate Descendant</button>
  </form>

  {#each instances as inst (inst.agent_id)}
    <article class="inst-card">
      <header>
        <strong>{inst.agent_id}</strong>
        <span class="badge">{inst.status} · depth {inst.generation_depth}/{inst.max_depth}</span>
      </header>
      <div class="meta">
        <span>Parent: {inst.parent_agent_id ?? "root"}</span>
        <span>Budget: ${inst.spent_budget_usd.toFixed(2)} / ${inst.lineage_budget_usd.toFixed(2)}</span>
      </div>
      {#if inst.status === "active"}
        <footer class="actions">
          <button type="button" class="danger" on:click={() => onHalt(inst.agent_id)}>
            Halt Subtree (AGT-09)
          </button>
        </footer>
      {/if}
    </article>
  {/each}
</section>

<style>
  .lineage-panel {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }
  .row,
  .actions {
    display: flex;
    gap: 0.45rem;
    align-items: center;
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
  .inst-card {
    padding: 0.55rem;
    border: 1px solid #1e293b;
    border-radius: 6px;
    background: #0f172a;
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
  }
  .inst-card header {
    display: flex;
    justify-content: space-between;
    font-size: 0.84rem;
  }
  .badge {
    font-size: 0.72rem;
    padding: 0.1rem 0.45rem;
    border-radius: 999px;
    background: #1e293b;
    color: #93c5fd;
  }
  .meta,
  .note {
    font-size: 0.76rem;
    color: #94a3b8;
    margin: 0;
  }
  .note {
    color: #86efac;
  }
  .actions {
    justify-content: flex-end;
  }
</style>
