<script lang="ts">
  import MarkdownPreview from "./MarkdownPreview.svelte";
  import type {
    ApprovalRow,
    ArtifactRow,
    GrantRow,
    TaskRow,
    TaskStepRow,
  } from "./daemonClient";

  export let tasks: TaskRow[] = [];
  export let approvals: ApprovalRow[] = [];
  export let grants: GrantRow[] = [];
  export let artifacts: ArtifactRow[] = [];
  export let selectedTaskId = "";
  export let selectedSteps: TaskStepRow[] = [];
  export let selectedArtifactContent = "";
  export let onSelectTask: (taskId: string) => void;
  export let onPropose: (objective: string) => void;
  export let onAuthorise: (taskId: string, selectedCaps: string[]) => void;
  export let onCancel: (taskId: string) => void;
  export let onComplete: (taskId: string) => void;
  export let onReconcile: (taskId: string, resolution: "complete" | "retry" | "cancel") => void;
  export let onDecision: (approvalId: string, approved: boolean) => void;
  export let onRevokeGrant: (grantId: string) => void;
  export let onInvokeTool: (taskId: string, tool: string, args: Record<string, unknown>) => void;
  export let onInspectArtifact: (artifactId: string) => void;

  let objectiveInput = "";
  let grantChoices: Record<string, boolean> = {
    "fs.list": true,
    "fs.read": true,
    calc: true,
    "fs.write": false,
  };
  let toolName = "fs.list";
  let toolArgPath = ".";
  let calcExpr = "42 * 18";
  let artifactViewMode: "preview" | "raw" = "preview";

  $: selectedTask = tasks.find((t) => t.task_id === selectedTaskId) ?? tasks[0] ?? null;
  $: taskGrants = grants.filter((g) => !selectedTask || !g.task_id || g.task_id === selectedTask.task_id);

  function submitProposal(): void {
    if (!objectiveInput.trim()) return;
    onPropose(objectiveInput.trim());
    objectiveInput = "";
  }

  function handleAuthorise(taskId: string): void {
    const caps = Object.entries(grantChoices)
      .filter(([, enabled]) => enabled)
      .map(([cap]) => cap);
    onAuthorise(taskId, caps);
  }

  function handleRunTool(): void {
    if (!selectedTask) return;
    const args: Record<string, unknown> =
      toolName === "calc" ? { expression: calcExpr } : { path: toolArgPath };
    onInvokeTool(selectedTask.task_id, toolName, args);
  }

  function stateBadge(st: string): string {
    if (st === "completed") return "bg-emerald-500/15 text-emerald-700 dark:text-emerald-300 border-emerald-500/30";
    if (st === "running") return "bg-sky-500/15 text-sky-700 dark:text-sky-300 border-sky-500/30";
    if (st === "awaiting_approval" || st === "reconciling" || st === "uncertain") {
      return "bg-amber-500/15 text-amber-800 dark:text-amber-300 border-amber-500/30";
    }
    if (st === "cancelled" || st === "failed") return "bg-rose-500/15 text-rose-700 dark:text-rose-300 border-rose-500/30";
    return "bg-slate-500/10 text-slate-700 dark:text-slate-300 dsi-hairline";
  }
</script>

<section class="space-y-4" aria-label="Operations Console">
  {#if approvals.length > 0}
    <div class="rounded-2xl border border-amber-500/40 bg-amber-500/10 p-4 space-y-3">
      <div class="text-xs font-semibold uppercase tracking-[0.12em] text-amber-800 dark:text-amber-300">
        Human Sovereignty Gate · {approvals.length} Pending HITL Approval(s)
      </div>
      {#each approvals as ap (ap.approval_id)}
        <div class="dsi-card rounded-xl p-3.5 flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3">
          <div class="space-y-1 text-xs">
            <div class="flex items-center gap-2">
              <span class="font-semibold text-slate-900 dark:text-slate-100">{ap.action_summary}</span>
              <span class="rounded-full bg-amber-500/20 px-2 py-0.5 text-[10px] font-mono text-amber-800 dark:text-amber-300">
                {ap.reversibility}
              </span>
            </div>
            <div class="text-[11px] font-mono text-slate-500 dark:text-slate-400">
              Target: {ap.target} · Task: {ap.task_id}
            </div>
          </div>
          <div class="flex items-center gap-2 shrink-0">
            <button
              type="button"
              on:click={() => onDecision(ap.approval_id, true)}
              class="rounded-lg bg-emerald-600 hover:bg-emerald-500 px-3 py-1.5 text-xs font-semibold text-white transition"
            >
              Approve
            </button>
            <button
              type="button"
              on:click={() => onDecision(ap.approval_id, false)}
              class="rounded-lg border border-rose-500/40 bg-rose-500/10 px-3 py-1.5 text-xs font-semibold text-rose-700 dark:text-rose-300"
            >
              Deny
            </button>
          </div>
        </div>
      {/each}
    </div>
  {/if}

  <form class="dsi-card rounded-2xl p-3.5 flex flex-col sm:flex-row gap-2.5" on:submit|preventDefault={submitProposal}>
    <input
      type="text"
      bind:value={objectiveInput}
      placeholder="Propose a bounded operational objective for Strategy decomposition..."
      aria-label="New task objective"
      class="flex-1 rounded-xl border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-3.5 py-2 text-xs text-slate-900 dark:text-slate-100 placeholder:text-slate-400 focus:outline-none focus:ring-2 focus:ring-amber-600/40"
    />
    <button
      type="submit"
      disabled={!objectiveInput.trim()}
      class="rounded-xl bg-gradient-to-r from-[#b58428] to-[#8f651b] dark:from-[#e3be75] dark:to-[#c29545] px-4 py-2 text-xs font-semibold text-white dark:text-[#090a0d] disabled:opacity-40 transition"
    >
      Propose Task
    </button>
  </form>

  <div class="grid grid-cols-1 @2xl:grid-cols-12 gap-4 min-w-0">
    <div class="@2xl:col-span-5 min-w-0 dsi-card rounded-2xl p-4 space-y-2.5">
      <div class="flex items-center justify-between">
        <h3 class="text-[11px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
          Task Queue ({tasks.length})
        </h3>
      </div>

      {#if tasks.length === 0}
        <p class="text-xs text-slate-500 dark:text-slate-400 py-6 text-center">
          No tasks proposed yet. Submit a bounded objective above.
        </p>
      {:else}
        <div class="space-y-2 max-h-[420px] overflow-y-auto pr-1">
          {#each tasks as t (t.task_id)}
            <button
              type="button"
              on:click={() => onSelectTask(t.task_id)}
              class={`w-full text-left rounded-xl border p-3 transition space-y-1.5 ${
                selectedTask?.task_id === t.task_id
                  ? "border-amber-600/60 dark:border-[#dab166]/60 bg-amber-500/8"
                  : "dsi-hairline hover:bg-black/[0.02] dark:hover:bg-white/[0.02]"
              }`}
            >
              <div class="flex items-start justify-between gap-2">
                <span class="text-xs font-semibold text-slate-900 dark:text-slate-100 line-clamp-2">
                  {t.objective}
                </span>
                <span class={`shrink-0 rounded-full border px-2 py-0.5 text-[10px] font-mono ${stateBadge(t.state)}`}>
                  {t.state}
                </span>
              </div>
              <div class="flex justify-between text-[10.5px] font-mono text-slate-500 dark:text-slate-400">
                <span>{t.task_id.slice(0, 14)}</span>
                <span>{t.budget.max_steps} steps · ${t.budget.max_cost_usd.toFixed(2)}</span>
              </div>
            </button>
          {/each}
        </div>
      {/if}
    </div>

    <div class="@2xl:col-span-7 min-w-0 space-y-4">
      {#if selectedTask}
        <div class="dsi-card rounded-2xl p-5 space-y-4">
          <div class="flex flex-wrap items-start justify-between gap-3">
            <div>
              <div class="text-[10.5px] font-mono text-slate-500 dark:text-slate-400">{selectedTask.task_id}</div>
              <h3 class="text-sm font-semibold text-slate-900 dark:text-[#f1efe9] mt-0.5">{selectedTask.objective}</h3>
            </div>
            <span class={`rounded-full border px-2.5 py-0.5 text-[10.5px] font-mono ${stateBadge(selectedTask.state)}`}>
              {selectedTask.state}
            </span>
          </div>

          {#if selectedTask.outcome_summary}
            <div class="rounded-xl dsi-card-subtle px-3.5 py-2.5 text-xs text-slate-700 dark:text-slate-300">
              {selectedTask.outcome_summary}
            </div>
          {/if}

          {#if selectedSteps.length > 0}
            <div class="space-y-1.5">
              <div class="text-[10.5px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
                Execution Plan Steps
              </div>
              {#each selectedSteps as step (step.step_id)}
                <div class="flex items-center justify-between rounded-lg dsi-card-subtle px-3 py-2 text-xs">
                  <span>{step.step_index + 1}. {step.description}</span>
                  <span class="font-mono text-[10px] text-slate-500">{step.status}</span>
                </div>
              {/each}
            </div>
          {/if}

          {#if selectedTask.state === "proposed"}
            <div class="rounded-xl dsi-card-subtle p-3.5 space-y-2.5">
              <div class="text-[10.5px] font-semibold uppercase tracking-[0.1em] text-slate-500 dark:text-slate-400">
                Scoped Permission Grants to Authorise
              </div>
              <div class="flex flex-wrap gap-3 text-xs">
                {#each Object.keys(grantChoices) as cap}
                  <label class="inline-flex items-center gap-1.5 cursor-pointer">
                    <input type="checkbox" bind:checked={grantChoices[cap]} class="rounded accent-amber-600" />
                    <span class="font-mono text-[11px]">{cap}</span>
                  </label>
                {/each}
              </div>
              <div class="flex gap-2 pt-1">
                <button
                  type="button"
                  on:click={() => handleAuthorise(selectedTask.task_id)}
                  class="rounded-xl bg-gradient-to-r from-[#b58428] to-[#8f651b] dark:from-[#e3be75] dark:to-[#c29545] px-3.5 py-1.5 text-xs font-semibold text-white dark:text-[#090a0d]"
                >
                  Authorise & Start Task
                </button>
                <button
                  type="button"
                  on:click={() => onCancel(selectedTask.task_id)}
                  class="rounded-xl border border-rose-500/40 px-3 py-1.5 text-xs font-medium text-rose-700 dark:text-rose-300"
                >
                  Cancel
                </button>
              </div>
            </div>
          {:else}
            <div class="flex flex-wrap gap-2">
              {#if selectedTask.state === "reconciling" || selectedTask.state === "uncertain"}
                <button
                  type="button"
                  on:click={() => onReconcile(selectedTask.task_id, "complete")}
                  class="rounded-xl bg-emerald-600 px-3 py-1.5 text-xs font-semibold text-white"
                >
                  Mark Complete
                </button>
                <button
                  type="button"
                  on:click={() => onReconcile(selectedTask.task_id, "retry")}
                  class="rounded-xl border dsi-hairline px-3 py-1.5 text-xs font-medium"
                >
                  Resume
                </button>
              {/if}
              {#if selectedTask.state === "running"}
                <button
                  type="button"
                  on:click={() => onComplete(selectedTask.task_id)}
                  class="rounded-xl border border-emerald-500/40 bg-emerald-500/10 px-3 py-1.5 text-xs font-semibold text-emerald-700 dark:text-emerald-300"
                >
                  Complete & Verify
                </button>
              {/if}
              {#if selectedTask.state === "running" || selectedTask.state === "awaiting_approval" || selectedTask.state === "reconciling"}
                <button
                  type="button"
                  on:click={() => onCancel(selectedTask.task_id)}
                  class="rounded-xl border border-rose-500/40 px-3 py-1.5 text-xs font-medium text-rose-700 dark:text-rose-300"
                >
                  Cancel Task
                </button>
              {/if}
            </div>
          {/if}

          {#if selectedTask.state === "running"}
            <div class="rounded-xl border dsi-hairline p-3.5 space-y-2.5">
              <div class="text-[10.5px] font-semibold uppercase tracking-[0.1em] text-slate-500 dark:text-slate-400">
                Execute Brokered Tool (L1/L5 Interposed)
              </div>
              <div class="flex flex-wrap gap-2">
                <select
                  bind:value={toolName}
                  class="rounded-lg border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-2.5 py-1.5 text-xs font-mono"
                >
                  <option value="fs.list">fs.list</option>
                  <option value="fs.read">fs.read</option>
                  <option value="calc">calc</option>
                </select>
                {#if toolName === "calc"}
                  <input
                    type="text"
                    bind:value={calcExpr}
                    class="flex-1 rounded-lg border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-2.5 py-1.5 text-xs font-mono"
                    aria-label="Calculator expression"
                  />
                {:else}
                  <input
                    type="text"
                    bind:value={toolArgPath}
                    class="flex-1 rounded-lg border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-2.5 py-1.5 text-xs font-mono"
                    aria-label="Workspace relative path"
                  />
                {/if}
                <button
                  type="button"
                  on:click={handleRunTool}
                  class="rounded-lg border dsi-hairline px-3 py-1.5 text-xs font-medium hover:bg-black/5 dark:hover:bg-white/5"
                >
                  Invoke
                </button>
              </div>
            </div>
          {/if}

          <div class="space-y-1.5">
            <div class="text-[10.5px] font-semibold uppercase tracking-[0.1em] text-slate-500 dark:text-slate-400">
              Permission Grants ({taskGrants.length})
            </div>
            {#if taskGrants.length === 0}
              <p class="text-[11px] text-slate-500">No grants issued for this scope.</p>
            {:else}
              <div class="flex flex-wrap gap-2">
                {#each taskGrants as g (g.grant_id)}
                  <div class="inline-flex items-center gap-2 rounded-lg border dsi-hairline px-2.5 py-1 text-[11px] font-mono">
                    <span class={g.revoked ? "line-through opacity-50" : "text-emerald-700 dark:text-emerald-300"}>
                      {g.capability} ({g.scope})
                    </span>
                    {#if !g.revoked}
                      <button
                        type="button"
                        on:click={() => onRevokeGrant(g.grant_id)}
                        class="text-rose-600 dark:text-rose-400 hover:underline text-[10px]"
                      >
                        Revoke
                      </button>
                    {/if}
                  </div>
                {/each}
              </div>
            {/if}
          </div>
        </div>
      {/if}

      <div class="dsi-card rounded-2xl p-5 space-y-3">
        <div class="flex items-center justify-between">
          <h3 class="text-[11px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
            Verified Artefacts ({artifacts.length})
          </h3>
        </div>
        {#if artifacts.length === 0}
          <p class="text-xs text-slate-500 dark:text-slate-400">No verified artefacts recorded yet.</p>
        {:else}
          <div class="space-y-2">
            {#each artifacts as art (art.artifact_id)}
              <div class="rounded-xl dsi-card-subtle px-3.5 py-2.5 flex items-center justify-between gap-3 text-xs">
                <div class="min-w-0">
                  <div class="font-medium truncate">{art.path.split("/").pop()}</div>
                  <div class="text-[10.5px] font-mono text-slate-500 dark:text-slate-400">
                    {art.media_type} · sha256:{art.sha256.slice(0, 14)}…
                  </div>
                </div>
                <button
                  type="button"
                  on:click={() => onInspectArtifact(art.artifact_id)}
                  class="rounded-lg border dsi-hairline px-2.5 py-1 text-[11px] font-medium hover:bg-black/5 dark:hover:bg-white/5 shrink-0"
                >
                  Inspect
                </button>
              </div>
            {/each}
          </div>
        {/if}

        {#if selectedArtifactContent}
          <div class="rounded-xl border dsi-hairline dsi-card-subtle p-3.5 space-y-2.5">
            <div class="flex items-center justify-between">
              <span class="text-[10.5px] font-mono uppercase tracking-wider text-slate-500 dark:text-slate-400">
                Artefact Inspector
              </span>
              <div class="inline-flex rounded-lg border dsi-hairline p-0.5 text-[10.5px]">
                <button
                  type="button"
                  on:click={() => (artifactViewMode = "preview")}
                  class={`rounded-md px-2 py-0.5 font-medium ${
                    artifactViewMode === "preview"
                      ? "bg-amber-500/20 text-amber-800 dark:text-[#e0b86b]"
                      : "text-slate-500 dark:text-slate-400"
                  }`}
                >
                  Preview
                </button>
                <button
                  type="button"
                  on:click={() => (artifactViewMode = "raw")}
                  class={`rounded-md px-2 py-0.5 font-medium font-mono ${
                    artifactViewMode === "raw"
                      ? "bg-amber-500/20 text-amber-800 dark:text-[#e0b86b]"
                      : "text-slate-500 dark:text-slate-400"
                  }`}
                >
                  Raw
                </button>
              </div>
            </div>
            <div class="max-h-64 overflow-auto">
              {#if artifactViewMode === "preview"}
                <MarkdownPreview content={selectedArtifactContent} />
              {:else}
                <pre class="text-[11px] font-mono whitespace-pre-wrap m-0">{selectedArtifactContent}</pre>
              {/if}
            </div>
          </div>
        {/if}
      </div>
    </div>
  </div>
</section>
