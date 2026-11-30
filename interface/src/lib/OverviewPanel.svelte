<script lang="ts">
  import type {
    BrainConfigSummary,
    DiscoveryResult,
    RuntimeStatus,
    WorkspaceTab,
  } from "../types";

  export let status: RuntimeStatus;
  export let brain: BrainConfigSummary | null = null;
  export let totalUsageUsd = 0;
  export let maxBudgetUsd = 10;
  export let auditVerified = true;
  export let auditCount = 0;
  export let taskCount = 0;
  export let skillCount = 0;
  export let instanceCount = 1;
  export let discovery: DiscoveryResult | null = null;
  export let discovering = false;
  export let onDiscover: () => void;
  export let onOpenBrainModal: () => void;
  export let onNavigate: (tab: WorkspaceTab) => void;
  export let onQuickObjective: (objective: string) => void;

  $: brainReady = status.brain_readiness === "brain_acquired";

  const AAWDS_COORDS = [
    { layer: "E · Envelope", value: "Event-driven + Memory Continuity", status: "Active" },
    { layer: "L1 · Capability", value: "Brokered Tools · Scoped FS · Memory IO", status: "Default-Deny" },
    { layer: "L2 · Cognition", value: "Bounded Python Worker · Read-Only DNA", status: "Isolated" },
    { layer: "L3 · Control", value: "Rust State Machine · Crash Recovery", status: "Deterministic" },
    { layer: "L4 · Banyan", value: "Lineage Depth & USD Quota Enforcement", status: "Hierarchical" },
    { layer: "L5 · Governance", value: "Hash-Chained Audit · Keychain · AGT-09", status: "Cryptographic" },
  ];

  const STARTERS = [
    "Audit workspace nutrients and summarize digital DNA constraints",
    "Propose a bounded data reconciliation task with scoped read grants",
    "Synthesize a declarative schema capability under sealed benchmarks",
  ];
</script>

<section class="space-y-5" aria-label="Seed Vitality Overview">
  <div class="dsi-card rounded-2xl p-5 sm:p-6 relative overflow-hidden">
    <div class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
      <div class="space-y-1.5 max-w-xl">
        <div class="inline-flex items-center gap-2">
          <span
            class={`h-2 w-2 rounded-full ${
              brainReady ? "bg-emerald-500" : "bg-amber-500 dark:bg-[#dab166]"
            }`}
          ></span>
          <span class="text-[10.5px] font-semibold uppercase tracking-[0.14em] text-slate-500 dark:text-slate-400">
            {brainReady ? "Stage II · Cognitive & Adaptive Readiness" : "Stage I · Germinated Seed Awaiting Brain"}
          </span>
        </div>
        <h2 class="text-lg sm:text-xl font-semibold tracking-tight text-slate-900 dark:text-[#f1efe9]">
          {brainReady
            ? "Autonomous Seed Active & Governed"
            : "Digital DNA Verified — Configure LLM Key to Awaken"}
        </h2>
        <p class="text-xs leading-relaxed text-slate-600 dark:text-slate-400">
          {#if brainReady}
            Brain bound to <span class="font-mono font-medium text-slate-800 dark:text-slate-200">{brain?.provider} / {brain?.model}</span>.
            Cognitive reasoning, skill transmutation, and bounded UI transfiguration are unlocked under Rust L5 governance.
          {:else}
            All {status.dna_files_verified} Markdown developmental specifications in
            <span class="font-mono">specifications/*.md</span> passed SHA-256 verification.
            Transmutation and Transfiguration remain safely locked until an LLM credential is stored in Keychain.
          {/if}
        </p>
      </div>

      <div class="flex flex-wrap items-center gap-2 shrink-0">
        {#if !brainReady}
          <button
            type="button"
            on:click={onOpenBrainModal}
            class="rounded-xl bg-gradient-to-r from-[#b58428] to-[#8f651b] dark:from-[#e3be75] dark:to-[#c29545] px-4 py-2 text-xs font-semibold text-white dark:text-[#090a0d] shadow-md hover:brightness-105 transition"
          >
            Acquire Brain Key
          </button>
        {:else}
          <button
            type="button"
            on:click={() => onNavigate("dialogue")}
            class="rounded-xl bg-gradient-to-r from-[#b58428] to-[#8f651b] dark:from-[#e3be75] dark:to-[#c29545] px-4 py-2 text-xs font-semibold text-white dark:text-[#090a0d] shadow-md hover:brightness-105 transition"
          >
            Open Dialogue
          </button>
        {/if}
        <button
          type="button"
          on:click={onDiscover}
          disabled={discovering}
          class="rounded-xl border dsi-hairline px-3.5 py-2 text-xs font-medium text-slate-700 dark:text-slate-200 hover:bg-black/5 dark:hover:bg-white/5 transition"
        >
          {discovering ? "Discovering..." : "Scan Nutrients"}
        </button>
      </div>
    </div>
  </div>

  <div class="grid grid-cols-2 @xl:grid-cols-4 gap-3 min-w-0">
    <div class="dsi-card rounded-xl p-4">
      <div class="text-[10px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
        Digital DNA Seal
      </div>
      <div class="mt-1.5 flex items-baseline justify-between">
        <span class="text-lg font-semibold dsi-tabular text-slate-900 dark:text-[#f1efe9]">
          {status.dna_files_verified} .md
        </span>
        <span class="text-[10.5px] font-mono text-emerald-700 dark:text-emerald-400">v{status.dna_version}</span>
      </div>
    </div>

    <div class="dsi-card rounded-xl p-4">
      <div class="text-[10px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
        Cryptographic Audit
      </div>
      <div class="mt-1.5 flex items-baseline justify-between">
        <span class="text-lg font-semibold dsi-tabular text-slate-900 dark:text-[#f1efe9]">
          {auditCount}
        </span>
        <span class={`text-[10.5px] font-medium ${auditVerified ? "text-emerald-700 dark:text-emerald-400" : "text-rose-500"}`}>
          {auditVerified ? "Chain Intact" : "Verify Fail"}
        </span>
      </div>
    </div>

    <div class="dsi-card rounded-xl p-4">
      <div class="text-[10px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
        Operations & Skills
      </div>
      <div class="mt-1.5 flex items-baseline justify-between">
        <span class="text-lg font-semibold dsi-tabular text-slate-900 dark:text-[#f1efe9]">
          {taskCount} · {skillCount}
        </span>
        <span class="text-[10.5px] text-slate-500 dark:text-slate-400">Tasks · Skills</span>
      </div>
    </div>

    <div class="dsi-card rounded-xl p-4">
      <div class="text-[10px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
        Lineage & Spend
      </div>
      <div class="mt-1.5 flex items-baseline justify-between">
        <span class="text-lg font-semibold dsi-tabular text-slate-900 dark:text-[#f1efe9]">
          ${totalUsageUsd.toFixed(3)}
        </span>
        <span class="text-[10.5px] font-mono text-slate-500 dark:text-slate-400">
          {instanceCount} nodes / ${maxBudgetUsd}
        </span>
      </div>
    </div>
  </div>

  <div class="grid grid-cols-1 @2xl:grid-cols-12 gap-4 min-w-0">
    <div class="@2xl:col-span-7 min-w-0 dsi-card rounded-2xl p-5 space-y-3">
      <div class="flex items-center justify-between">
        <h3 class="text-xs font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
          AAWDS Coordinate Posture (S = &lt;E, L1..L5&gt;)
        </h3>
        <button
          type="button"
          on:click={() => onNavigate("governance")}
          class="text-[11px] font-medium text-amber-700 dark:text-[#dab166] hover:underline"
        >
          Inspect DNA & Audit →
        </button>
      </div>
      <div class="divide-y dsi-hairline">
        {#each AAWDS_COORDS as row}
          <div class="py-2.5 flex items-center justify-between gap-3 text-xs">
            <div>
              <span class="font-mono font-medium text-slate-900 dark:text-slate-100">{row.layer}</span>
              <p class="text-[11px] text-slate-500 dark:text-slate-400">{row.value}</p>
            </div>
            <span class="shrink-0 rounded-full border dsi-hairline px-2.5 py-0.5 text-[10px] font-medium text-slate-600 dark:text-slate-300">
              {row.status}
            </span>
          </div>
        {/each}
      </div>
    </div>

    <div class="@2xl:col-span-5 min-w-0 space-y-4">
      <div class="dsi-card rounded-2xl p-5 space-y-3">
        <h3 class="text-xs font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
          Environment Nutrients
        </h3>
        {#if discovery}
          <div class="text-xs space-y-2">
            <div class="flex justify-between">
              <span class="text-slate-500 dark:text-slate-400">Frameworks</span>
              <span class="font-mono text-[11px] text-slate-800 dark:text-slate-200">
                DSI {discovery.dna_manifest?.frameworks.dsi ?? "0.1"} · AAWDS {discovery.dna_manifest?.frameworks.aawds ?? "0.2"}
              </span>
            </div>
            <div>
              <span class="text-[11px] text-slate-500 dark:text-slate-400">Workspace Entries ({discovery.worker_discovery.workspace_entries.length})</span>
              {#if discovery.worker_discovery.workspace_entries.length === 0}
                <p class="text-[11px] italic text-slate-500 dark:text-slate-400 mt-1">
                  Clean isolated workspace — no external files staged.
                </p>
              {:else}
                <div class="flex flex-wrap gap-1.5 mt-1.5">
                  {#each discovery.worker_discovery.workspace_entries.slice(0, 8) as f}
                    <span class="rounded-md dsi-card-subtle px-2 py-0.5 text-[10.5px] font-mono">{f}</span>
                  {/each}
                </div>
              {/if}
            </div>
          </div>
        {:else}
          <p class="text-xs text-slate-500 dark:text-slate-400">
            Run nutrient discovery to enumerate verified `.md` DNA blueprints and authorized workspace artifacts.
          </p>
        {/if}
      </div>

      <div class="dsi-card rounded-2xl p-5 space-y-2.5">
        <h3 class="text-xs font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
          {brainReady ? "Executive Launchpad" : "Unlock Sequence"}
        </h3>
        {#each STARTERS as starter}
          <button
            type="button"
            disabled={!brainReady}
            on:click={() => onQuickObjective(starter)}
            class="w-full text-left rounded-xl border dsi-hairline px-3 py-2 text-[11.5px] text-slate-700 dark:text-slate-200 hover:border-amber-600/50 dark:hover:border-[#dab166]/50 hover:bg-black/[0.02] dark:hover:bg-white/[0.02] disabled:opacity-45 disabled:cursor-not-allowed transition"
          >
            {starter}
          </button>
        {/each}
      </div>
    </div>
  </div>
</section>
