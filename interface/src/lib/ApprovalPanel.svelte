<script lang="ts">
  import type { ApprovalRow } from "./daemonClient";

  export let approvals: ApprovalRow[] = [];
  export let onDecision: (approvalId: string, approved: boolean) => void;
</script>

<section class="approval-panel" aria-label="Pending Approvals">
  {#if approvals.length === 0}
    <p class="empty">No pending HITL approvals.</p>
  {:else}
    {#each approvals as ap (ap.approval_id)}
      <article class="approval-card">
        <header>
          <strong>Approval Required</strong>
          <span class="rev">{ap.reversibility}</span>
        </header>
        <p class="summary">{ap.action_summary}</p>
        <div class="meta">Target: {ap.target} · Task: {ap.task_id}</div>
        <footer class="actions">
          <button type="button" on:click={() => onDecision(ap.approval_id, true)}>Approve</button>
          <button type="button" class="danger" on:click={() => onDecision(ap.approval_id, false)}>
            Deny
          </button>
        </footer>
      </article>
    {/each}
  {/if}
</section>

<style>
  .approval-panel {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }
  .approval-card {
    padding: 0.6rem;
    border: 1px solid #f59e0b;
    border-radius: 6px;
    background: #0f172a;
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }
  .approval-card header {
    display: flex;
    justify-content: space-between;
    font-size: 0.85rem;
  }
  .rev {
    font-size: 0.72rem;
    padding: 0.1rem 0.45rem;
    border-radius: 999px;
    background: #451a03;
    color: #fcd34d;
  }
  .summary {
    margin: 0;
    font-size: 0.8rem;
    word-break: break-word;
  }
  .meta {
    font-size: 0.74rem;
    color: #94a3b8;
  }
  .actions {
    display: flex;
    gap: 0.45rem;
    justify-content: flex-end;
  }
  .empty {
    font-size: 0.8rem;
    color: #94a3b8;
  }
</style>
