<script lang="ts">
  import type {
    ArtifactRow,
    GrantRow,
    InstanceRow,
    ScheduleRow,
    SkillRow,
    TaskRow,
  } from "./daemonClient";
  import type {
    BrainConfigSummary,
    DiscoveryResult,
    RuntimeStatus,
    ViewSpec,
    WorkspaceTab,
  } from "../types";

  export let status: RuntimeStatus;
  export let brain: BrainConfigSummary | null = null;
  export let discovery: DiscoveryResult | null = null;
  export let tasks: TaskRow[] = [];
  export let skills: SkillRow[] = [];
  export let grants: GrantRow[] = [];
  export let artifacts: ArtifactRow[] = [];
  export let schedules: ScheduleRow[] = [];
  export let instances: InstanceRow[] = [];
  export let activeView: ViewSpec | null = null;
  export let totalUsageUsd = 0;
  export let maxBudgetUsd = 10;
  export let auditCount = 0;
  export let auditVerified = true;
  export let voiceSpeakEnabled = false;
  export let onToggleVoiceSpeak: () => void;
  export let onNavigate: (tab: WorkspaceTab) => void;
  export let onOpenBrain: () => void;
  export let onOpenAdmin: () => void;
  export let onDiscover: () => void;
  export let onSelectTaskAndOpen: (taskId: string) => void;
  export let onAuthoriseQuick: (taskId: string) => void;

  $: activeGrants = grants.filter((g) => !g.revoked);
  $: candidatePeripherals = skills.filter((s) => s.lifecycle_state !== "active");
  $: childNodes = instances.filter((i) => Boolean(i.parent_agent_id));
  $: budgetPct = maxBudgetUsd > 0 ? Math.min(100, (totalUsageUsd / maxBudgetUsd) * 100) : 0;

  function taskDot(st: string): string {
    if (st === "running") return "bg-sky-500 animate-pulse";
    if (st === "completed") return "bg-emerald-500";
    if (st === "awaiting_approval" || st === "reconciling" || st === "uncertain") return "bg-amber-500";
    if (st === "cancelled" || st === "failed") return "bg-rose-500";
    return "bg-slate-400";
  }
</script>

<aside
  class="w-72 shrink-0 h-full overflow-y-auto overflow-x-hidden border-l dsi-hairline dsi-glass p-4 space-y-5"
  aria-label="Mission Environment and Telemetry Inspector"
>
  <section class="space-y-2.5">
    <div class="flex items-center justify-between">
      <h3 class="text-[11px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
        Environment
      </h3>
      <button
        type="button"
        on:click={onOpenAdmin}
        class="text-xs text-slate-500 hover:text-slate-900 dark:hover:text-white"
        aria-label="Open admin and environment settings"
      >
        ⚙
      </button>
    </div>

    <div class="dsi-card-subtle rounded-2xl p-3 space-y-2 text-xs">
      <button
        type="button"
        on:click={onOpenBrain}
        class="w-full flex items-center justify-between gap-2 text-left hover:text-amber-700 dark:hover:text-[#e0b86b] transition"
      >
        <span class="text-slate-500 dark:text-slate-400">LLM Brain</span>
        <span class="font-mono font-medium truncate">
          {brain ? `${brain.provider}/${brain.model}` : "Configure Key →"}
        </span>
      </button>
      <div class="flex items-center justify-between gap-2">
        <span class="text-slate-500 dark:text-slate-400">DNA Seal</span>
        <button
          type="button"
          on:click={() => onNavigate("governance")}
          class="font-mono text-emerald-700 dark:text-emerald-400 hover:underline"
        >
          {status.dna_files_verified} .md v{status.dna_version}
        </button>
      </div>
      <div class="flex items-center justify-between gap-2">
        <span class="text-slate-500 dark:text-slate-400">Workspace</span>
        <button
          type="button"
          on:click={onDiscover}
          class="font-mono text-[11px] text-slate-700 dark:text-slate-300 hover:underline"
        >
          {discovery ? `${discovery.worker_discovery.workspace_entries.length} entries` : "Scan →"}
        </button>
      </div>
      <div class="flex items-center justify-between gap-2 pt-1 border-t dsi-hairline">
        <span class="text-slate-500 dark:text-slate-400">Voice Output</span>
        <button
          type="button"
          on:click={onToggleVoiceSpeak}
          aria-pressed={voiceSpeakEnabled}
          aria-label="Toggle voice read-aloud"
          class={`w-9 h-5 rounded-full p-0.5 transition ${
            voiceSpeakEnabled ? "bg-sky-500" : "bg-slate-300 dark:bg-slate-700"
          }`}
        >
          <span
            class={`block h-4 w-4 rounded-full bg-white shadow transition-transform ${
              voiceSpeakEnabled ? "translate-x-4" : "translate-x-0"
            }`}
          ></span>
        </button>
      </div>
    </div>
  </section>

  <section class="space-y-2">
    <div class="flex items-center justify-between">
      <h3 class="text-[11px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
        Jobs Orchestrated ({tasks.length})
      </h3>
      <button
        type="button"
        on:click={() => onNavigate("operations")}
        class="text-[11px] text-amber-700 dark:text-[#e0b86b] hover:underline"
      >
        All ›
      </button>
    </div>

    {#if tasks.length === 0}
      <p class="text-[11px] text-slate-500 dark:text-slate-400 dsi-card-subtle rounded-xl px-3 py-2.5">
        No background jobs orchestrated yet.
      </p>
    {:else}
      <div class="space-y-1.5">
        {#each tasks.slice(0, 4) as t (t.task_id)}
          <div class="dsi-card-subtle rounded-xl px-3 py-2 space-y-1.5 text-xs">
            <div class="flex items-start justify-between gap-2">
              <button
                type="button"
                on:click={() => onSelectTaskAndOpen(t.task_id)}
                class="text-left font-medium text-slate-800 dark:text-slate-100 line-clamp-2 hover:underline"
              >
                {t.objective}
              </button>
              <span class={`mt-1 h-2 w-2 rounded-full shrink-0 ${taskDot(t.state)}`}></span>
            </div>
            <div class="flex items-center justify-between text-[10.5px] font-mono text-slate-500 dark:text-slate-400">
              <span>{t.state}</span>
              {#if t.state === "proposed"}
                <button
                  type="button"
                  on:click={() => onAuthoriseQuick(t.task_id)}
                  class="text-amber-700 dark:text-[#e0b86b] font-semibold hover:underline"
                >
                  Authorise ›
                </button>
              {:else}
                <span>${t.budget.max_cost_usd.toFixed(2)} cap</span>
              {/if}
            </div>
          </div>
        {/each}
      </div>
    {/if}
  </section>

  <section class="space-y-2">
    <div class="flex items-center justify-between">
      <h3 class="text-[11px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
        Peripherals in Development
      </h3>
    </div>
    <div class="dsi-card-subtle rounded-xl p-3 space-y-2 text-[11.5px]">
      <button
        type="button"
        on:click={() => onNavigate("transfigure")}
        class="w-full flex items-center justify-between hover:underline"
      >
        <span class="text-slate-600 dark:text-slate-300">Transfigured Surface</span>
        <span class="font-mono text-[10.5px] text-amber-700 dark:text-[#e0b86b]">
          {activeView ? activeView.kind : "compact seed"}
        </span>
      </button>
      <button
        type="button"
        on:click={() => onNavigate("evolution")}
        class="w-full flex items-center justify-between hover:underline"
      >
        <span class="text-slate-600 dark:text-slate-300">Skill Candidates</span>
        <span class="font-mono text-[10.5px]">
          {candidatePeripherals.length} staged · {skills.length - candidatePeripherals.length} active
        </span>
      </button>
      <button
        type="button"
        on:click={() => onNavigate("continuity")}
        class="w-full flex items-center justify-between hover:underline"
      >
        <span class="text-slate-600 dark:text-slate-300">Active Schedules</span>
        <span class="font-mono text-[10.5px]">{schedules.filter((s) => s.enabled).length} armed</span>
      </button>
      <button
        type="button"
        on:click={() => onNavigate("governance")}
        class="w-full flex items-center justify-between hover:underline"
      >
        <span class="text-slate-600 dark:text-slate-300">Banyan Descendants</span>
        <span class="font-mono text-[10.5px]">{childNodes.length} spawned</span>
      </button>
    </div>
  </section>

  <section class="space-y-2">
    <div class="flex items-center justify-between text-xs">
      <span class="text-[11px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
        Budget & Audit
      </span>
      <span class="font-mono text-[11px] dsi-tabular">${totalUsageUsd.toFixed(3)} / ${maxBudgetUsd}</span>
    </div>
    <div class="h-1.5 rounded-full bg-black/10 dark:bg-white/10 overflow-hidden">
      <div class="h-full rounded-full bg-gradient-to-r from-[#b58428] to-sky-500 dark:from-[#e0b86b] dark:to-sky-400" style="width: {budgetPct}%"></div>
    </div>
    <div class="flex items-center justify-between text-[10.5px] font-mono text-slate-500 dark:text-slate-400">
      <span>{auditVerified ? "✓ Audit Intact" : "✕ Chain Alert"}</span>
      <span>{auditCount} entries</span>
    </div>
  </section>

  <section class="space-y-1.5 text-xs">
    <button
      type="button"
      on:click={() => onNavigate("operations")}
      class="w-full dsi-card-subtle rounded-xl px-3 py-2 flex items-center justify-between hover:bg-black/5 dark:hover:bg-white/5 transition"
    >
      <span class="font-medium">Tools & Grants</span>
      <span class="font-mono text-[11px] text-slate-500 dark:text-slate-400">{activeGrants.length} active ›</span>
    </button>
    <button
      type="button"
      on:click={() => onNavigate("operations")}
      class="w-full dsi-card-subtle rounded-xl px-3 py-2 flex items-center justify-between hover:bg-black/5 dark:hover:bg-white/5 transition"
    >
      <span class="font-medium">Verified Artifacts</span>
      <span class="font-mono text-[11px] text-emerald-700 dark:text-emerald-400">+{artifacts.length} files ›</span>
    </button>
  </section>
</aside>
