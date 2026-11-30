<script lang="ts">
  import type { MemoryRow, ScheduleRow } from "./daemonClient";

  export let schedules: ScheduleRow[] = [];
  export let memories: MemoryRow[] = [];
  export let infoNotice = "";
  export let onCreateReminder: (label: string, delaySec: number) => void;
  export let onCancelSchedule: (scheduleId: string) => void;
  export let onReflect: () => void;
  export let onCorrectMemory: (memoryId: string, content: string) => void;
  export let onDeleteMemory: (memoryId: string) => void;
  export let onBackup: () => void;
  export let onExport: () => void;

  let reminderLabel = "";
  let reminderDelay = 60;
  let editingId = "";
  let editText = "";

  function addReminder(): void {
    if (!reminderLabel.trim()) return;
    onCreateReminder(reminderLabel.trim(), Number(reminderDelay) || 60);
    reminderLabel = "";
  }

  function submitEdit(id: string): void {
    if (!editText.trim()) return;
    onCorrectMemory(id, editText.trim());
    editingId = "";
    editText = "";
  }
</script>

<section class="continuity" aria-label="Continuity, Memory, and Schedules">
  <div class="toolbar">
    <button type="button" on:click={onReflect}>Run Reflection</button>
    <button type="button" on:click={onBackup}>Backup Snapshot</button>
    <button type="button" on:click={onExport}>Export Bundle</button>
  </div>

  {#if infoNotice}
    <p class="notice">{infoNotice}</p>
  {/if}

  <div class="block">
    <h3>Reminders & Schedules</h3>
    <form class="row" on:submit|preventDefault={addReminder}>
      <input type="text" bind:value={reminderLabel} placeholder="Reminder label..." aria-label="Reminder label" />
      <input type="number" bind:value={reminderDelay} min="5" style="width:84px" aria-label="Delay seconds" />
      <button type="submit">Schedule</button>
    </form>
    {#each schedules as s (s.schedule_id)}
      <div class="item">
        <span>{s.label} · <em>{s.status}</em> (missed: {s.missed_count})</span>
        {#if s.enabled}
          <button type="button" class="danger" on:click={() => onCancelSchedule(s.schedule_id)}>Cancel</button>
        {/if}
      </div>
    {/each}
  </div>

  <div class="block">
    <h3>Memory & Lessons</h3>
    {#if memories.length === 0}
      <p class="empty">No stored memory records yet.</p>
    {/if}
    {#each memories as m (m.memory_id)}
      <div class="item col">
        <div class="item-head">
          <span class="tag">{m.epistemic_label}</span>
          <div class="btns">
            <button type="button" on:click={() => { editingId = m.memory_id; editText = m.content; }}>
              Correct
            </button>
            <button type="button" class="danger" on:click={() => onDeleteMemory(m.memory_id)}>Delete</button>
          </div>
        </div>
        <p class="mem-text">{m.content}</p>
        {#if m.corrected_from_id}
          <span class="meta">Corrected from: {m.corrected_from_id}</span>
        {/if}
        {#if editingId === m.memory_id}
          <form class="row" on:submit|preventDefault={() => submitEdit(m.memory_id)}>
            <input type="text" bind:value={editText} aria-label="Corrected memory content" />
            <button type="submit">Save</button>
          </form>
        {/if}
      </div>
    {/each}
  </div>
</section>

<style>
  .continuity {
    display: flex;
    flex-direction: column;
    gap: 0.65rem;
  }
  .toolbar,
  .row,
  .btns {
    display: flex;
    gap: 0.4rem;
    flex-wrap: wrap;
  }
  .block {
    padding: 0.6rem;
    border: 1px solid #1e293b;
    border-radius: 6px;
    background: #0f172a;
    display: flex;
    flex-direction: column;
    gap: 0.45rem;
  }
  .block h3 {
    margin: 0;
    font-size: 0.85rem;
  }
  .row input {
    flex: 1;
    padding: 0.35rem 0.5rem;
    border-radius: 6px;
    border: 1px solid #334155;
    background: #020617;
    color: #f8fafc;
  }
  .item {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 0.5rem;
    padding: 0.4rem;
    border-top: 1px solid #1e293b;
    font-size: 0.8rem;
  }
  .item.col {
    flex-direction: column;
    align-items: stretch;
  }
  .item-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .tag {
    font-size: 0.7rem;
    padding: 0.1rem 0.45rem;
    border-radius: 999px;
    background: #1e293b;
    color: #93c5fd;
  }
  .mem-text {
    margin: 0.2rem 0 0;
  }
  .meta,
  .empty,
  .notice {
    font-size: 0.76rem;
    color: #94a3b8;
    margin: 0;
  }
  .notice {
    color: #86efac;
  }
</style>
