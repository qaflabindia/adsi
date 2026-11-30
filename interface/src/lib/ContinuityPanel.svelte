<script lang="ts">
  import type { MemoryRow, ScheduleRow } from "./daemonClient";

  export let schedules: ScheduleRow[] = [];
  export let memories: MemoryRow[] = [];
  export let infoNotice = "";
  export let brainReady = false;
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

  function epistemicClass(label: string): string {
    if (label === "verified_outcome" || label === "observed") {
      return "bg-emerald-500/15 text-emerald-700 dark:text-emerald-300 border-emerald-500/30";
    }
    if (label === "user_corrected") {
      return "bg-amber-500/15 text-amber-800 dark:text-amber-300 border-amber-500/30";
    }
    return "bg-sky-500/15 text-sky-700 dark:text-sky-300 border-sky-500/30";
  }
</script>

<section class="space-y-4" aria-label="Continuity, Memory, and Schedules">
  <div class="dsi-card rounded-2xl p-4 flex flex-wrap items-center justify-between gap-3">
    <div class="flex flex-wrap gap-2">
      <button
        type="button"
        disabled={!brainReady}
        on:click={onReflect}
        class="rounded-xl bg-gradient-to-r from-[#b58428] to-[#8f651b] dark:from-[#e3be75] dark:to-[#c29545] px-3.5 py-2 text-xs font-semibold text-white dark:text-[#090a0d] disabled:opacity-40"
      >
        Synthesize Reflection
      </button>
      <button
        type="button"
        on:click={onBackup}
        class="rounded-xl border dsi-hairline px-3.5 py-2 text-xs font-medium hover:bg-black/5 dark:hover:bg-white/5"
      >
        Create Backup Snapshot
      </button>
      <button
        type="button"
        on:click={onExport}
        class="rounded-xl border dsi-hairline px-3.5 py-2 text-xs font-medium hover:bg-black/5 dark:hover:bg-white/5"
      >
        Export Portable Bundle
      </button>
    </div>

    <span class="text-[11px] font-mono text-slate-500 dark:text-slate-400">
      {memories.length} memories · {schedules.length} schedules
    </span>
  </div>

  {#if infoNotice}
    <div class="rounded-xl border border-emerald-500/30 bg-emerald-500/10 px-4 py-2.5 text-xs text-emerald-800 dark:text-emerald-300">
      {infoNotice}
    </div>
  {/if}

  <div class="grid grid-cols-1 @2xl:grid-cols-12 gap-4 min-w-0">
    <div class="@2xl:col-span-5 min-w-0 dsi-card rounded-2xl p-5 space-y-3.5">
      <h3 class="text-[11px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
        Autonomous Schedules & Reminders
      </h3>
      <form class="flex gap-2" on:submit|preventDefault={addReminder}>
        <input
          type="text"
          bind:value={reminderLabel}
          placeholder="Reminder objective..."
          aria-label="Reminder label"
          class="flex-1 rounded-xl border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-3 py-1.5 text-xs"
        />
        <input
          type="number"
          bind:value={reminderDelay}
          min="5"
          aria-label="Delay seconds"
          class="w-20 rounded-xl border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-2.5 py-1.5 text-xs font-mono"
        />
        <button
          type="submit"
          class="rounded-xl border dsi-hairline px-3 py-1.5 text-xs font-semibold hover:bg-black/5 dark:hover:bg-white/5"
        >
          Add
        </button>
      </form>

      {#if schedules.length === 0}
        <p class="text-xs text-slate-500 dark:text-slate-400 py-4 text-center">No scheduled triggers registered.</p>
      {:else}
        <div class="space-y-2">
          {#each schedules as s (s.schedule_id)}
            <div class="rounded-xl dsi-card-subtle px-3.5 py-2.5 flex items-center justify-between gap-2 text-xs">
              <div>
                <div class="font-medium">{s.label}</div>
                <div class="text-[10.5px] font-mono text-slate-500 dark:text-slate-400">
                  {s.status} · missed: {s.missed_count}
                </div>
              </div>
              {#if s.enabled}
                <button
                  type="button"
                  on:click={() => onCancelSchedule(s.schedule_id)}
                  class="rounded-lg border border-rose-500/40 px-2.5 py-1 text-[10.5px] font-medium text-rose-700 dark:text-rose-300"
                >
                  Cancel
                </button>
              {/if}
            </div>
          {/each}
        </div>
      {/if}
    </div>

    <div class="@2xl:col-span-7 min-w-0 dsi-card rounded-2xl p-5 space-y-3.5">
      <h3 class="text-[11px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
        Epistemic Memory Ledger (GEN-01 Separation)
      </h3>
      {#if memories.length === 0}
        <p class="text-xs text-slate-500 dark:text-slate-400 py-6 text-center">
          No consolidated memories yet. Run Reflection once dialogue history exists.
        </p>
      {:else}
        <div class="space-y-2.5 max-h-[420px] overflow-y-auto pr-1">
          {#each memories as m (m.memory_id)}
            <div class="rounded-xl dsi-card-subtle p-3.5 space-y-2 text-xs">
              <div class="flex items-center justify-between gap-2">
                <span class={`rounded-full border px-2.5 py-0.5 text-[10px] font-mono ${epistemicClass(m.epistemic_label)}`}>
                  {m.epistemic_label}
                </span>
                <div class="flex gap-1.5">
                  <button
                    type="button"
                    on:click={() => { editingId = m.memory_id; editText = m.content; }}
                    class="rounded-lg border dsi-hairline px-2 py-0.5 text-[10.5px] font-medium"
                  >
                    Correct
                  </button>
                  <button
                    type="button"
                    on:click={() => onDeleteMemory(m.memory_id)}
                    class="rounded-lg border border-rose-500/40 px-2 py-0.5 text-[10.5px] font-medium text-rose-700 dark:text-rose-300"
                  >
                    Delete
                  </button>
                </div>
              </div>
              <p class="m-0 leading-relaxed text-slate-800 dark:text-slate-200">{m.content}</p>
              {#if m.corrected_from_id}
                <div class="text-[10px] font-mono text-slate-500 dark:text-slate-400">
                  Supersedes {m.corrected_from_id}
                </div>
              {/if}
              {#if editingId === m.memory_id}
                <form class="flex gap-2 pt-1" on:submit|preventDefault={() => submitEdit(m.memory_id)}>
                  <input
                    type="text"
                    bind:value={editText}
                    aria-label="Corrected memory content"
                    class="flex-1 rounded-lg border dsi-hairline bg-white dark:bg-[#090b10] px-2.5 py-1.5 text-xs"
                  />
                  <button
                    type="submit"
                    class="rounded-lg bg-amber-600 px-3 py-1.5 text-xs font-semibold text-white"
                  >
                    Save Correction
                  </button>
                </form>
              {/if}
            </div>
          {/each}
        </div>
      {/if}
    </div>
  </div>
</section>
