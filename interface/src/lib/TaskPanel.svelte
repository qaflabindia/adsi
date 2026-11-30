<script lang="ts">
  import type { TaskRow } from "./daemonClient";

  export let tasks: TaskRow[] = [];
  export let onPropose: (objective: string) => void;
  export let onAuthorise: (taskId: string) => void;
  export let onCancel: (taskId: string) => void;
  export let onReconcile: (taskId: string, resolution: "complete" | "retry" | "cancel") => void = () => {};

  let objectiveInput = "";

  function submitProposal(): void {
    if (!objectiveInput.trim()) return;
    onPropose(objectiveInput.trim());
    objectiveInput = "";
  }
</script>

<section class="task-panel" aria-label="Task Manager">
  <form class="propose-row" on:submit|preventDefault={submitProposal}>
    <input
      type="text"
      bind:value={objectiveInput}
      placeholder="Propose a bounded task objective..."
      aria-label="New task objective"
    />
    <button type="submit">Propose Task</button>
  </form>

  {#if tasks.length === 0}
    <p class="empty">No tasks proposed yet.</p>
  {:else}
    {#each tasks as t (t.task_id)}
      <article class="task-card">
        <header>
          <strong>{t.objective}</strong>
          <span class="state">{t.state}</span>
        </header>
        <div class="meta">
          <span>ID: {t.task_id}</span>
          <span>Budget: {t.budget.max_steps} steps · ${t.budget.max_cost_usd.toFixed(2)}</span>
        </div>
        {#if t.outcome_summary}
          <p class="outcome">{t.outcome_summary}</p>
        {/if}
        <footer class="actions">
          {#if t.state === "proposed"}
            <button type="button" on:click={() => onAuthorise(t.task_id)}>Authorise</button>
          {/if}
          {#if t.state === "reconciling" || t.state === "uncertain"}
            <button type="button" on:click={() => onReconcile(t.task_id, "complete")}>Mark Complete</button>
            <button type="button" on:click={() => onReconcile(t.task_id, "retry")}>Resume</button>
          {/if}
          {#if t.state === "running" || t.state === "awaiting_approval" || t.state === "proposed" || t.state === "reconciling"}
            <button type="button" class="danger" on:click={() => onCancel(t.task_id)}>Cancel</button>
          {/if}
        </footer>
      </article>
    {/each}
  {/if}
</section>

<style>
  .task-panel {
    display: flex;
    flex-direction: column;
    gap: 0.55rem;
  }
  .propose-row {
    display: flex;
    gap: 0.45rem;
  }
  .propose-row input {
    flex: 1;
    padding: 0.4rem 0.55rem;
    border-radius: 6px;
    border: 1px solid #334155;
    background: #0f172a;
    color: #f8fafc;
  }
  .task-card {
    padding: 0.6rem;
    border: 1px solid #1e293b;
    border-radius: 6px;
    background: #0f172a;
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }
  .task-card header {
    display: flex;
    justify-content: space-between;
    gap: 0.5rem;
    font-size: 0.85rem;
  }
  .state {
    font-size: 0.72rem;
    padding: 0.1rem 0.45rem;
    border-radius: 999px;
    background: #1e293b;
    color: #7dd3fc;
  }
  .meta {
    display: flex;
    gap: 0.75rem;
    font-size: 0.74rem;
    color: #94a3b8;
  }
  .outcome {
    margin: 0.25rem 0 0;
    font-size: 0.8rem;
    white-space: pre-wrap;
  }
  .actions {
    display: flex;
    gap: 0.4rem;
    justify-content: flex-end;
  }
  .empty {
    font-size: 0.8rem;
    color: #94a3b8;
  }
</style>
