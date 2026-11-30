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
  export let onOpenBrainModal: () => void;

  let gapObjective = "Reconcile warehouse SKU identifiers without dropping unmatched rows";
  let suiteId = "inventory_reconciliation_v1";

  function submitPropose(): void {
    if (!gapObjective.trim() || !brainUnlocked) return;
    onProposeSkill(gapObjective.trim());
  }

  function lifecycleClass(st: string): string {
    if (st === "active") return "bg-emerald-500/15 text-emerald-700 dark:text-emerald-300 border-emerald-500/30";
    if (st === "tested") return "bg-sky-500/15 text-sky-700 dark:text-sky-300 border-sky-500/30";
    if (st === "quarantined" || st === "rolled_back") {
      return "bg-rose-500/15 text-rose-700 dark:text-rose-300 border-rose-500/30";
    }
    return "bg-amber-500/15 text-amber-800 dark:text-amber-300 border-amber-500/30";
  }
</script>

<section class="space-y-4" aria-label="Capability Evolution Laboratory">
  <div class="dsi-card rounded-2xl p-5 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
    <div class="space-y-1">
      <div class="text-[10.5px] font-semibold uppercase tracking-[0.14em] text-slate-500 dark:text-slate-400">
        Execution Isolation Gate
      </div>
      <h3 class="text-sm font-semibold text-slate-900 dark:text-[#f1efe9]">
        OS Seatbelt Adversarial Probe (Python Sandboxed Execution)
      </h3>
      {#if sandbox}
        <div class="flex flex-wrap gap-2 pt-1 text-[11px] font-mono">
          <span class={sandbox.network_blocked ? "text-emerald-700 dark:text-emerald-400" : "text-rose-500"}>
            {sandbox.network_blocked ? "✓" : "✕"} Network Blocked
          </span>
          <span class={sandbox.secret_read_blocked ? "text-emerald-700 dark:text-emerald-400" : "text-rose-500"}>
            {sandbox.secret_read_blocked ? "✓" : "✕"} Secret Read Blocked
          </span>
          <span class={sandbox.outside_write_blocked ? "text-emerald-700 dark:text-emerald-400" : "text-rose-500"}>
            {sandbox.outside_write_blocked ? "✓" : "✕"} Escape Write Blocked
          </span>
        </div>
      {/if}
    </div>

    <div class="flex items-center gap-2.5 shrink-0">
      {#if sandbox}
        <span
          class={`rounded-full border px-3 py-1 text-[11px] font-mono ${
            sandbox.passed
              ? "border-emerald-500/40 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300"
              : "border-rose-500/40 bg-rose-500/10 text-rose-700 dark:text-rose-300"
          }`}
        >
          {sandbox.mechanism}: {sandbox.passed ? "PASS" : "DISABLED"}
        </span>
      {/if}
      <button
        type="button"
        on:click={onCheckSandbox}
        class="rounded-xl border dsi-hairline px-3.5 py-2 text-xs font-medium hover:bg-black/5 dark:hover:bg-white/5 transition"
      >
        Verify Sandbox Gate
      </button>
    </div>
  </div>

  {#if !brainUnlocked}
    <div class="dsi-card rounded-2xl p-6 flex flex-col sm:flex-row sm:items-center justify-between gap-4 border-amber-500/30">
      <div class="space-y-1">
        <div class="text-[10.5px] font-semibold uppercase tracking-[0.12em] text-amber-700 dark:text-[#dab166]">
          Transmutation Gated
        </div>
        <p class="text-xs text-slate-600 dark:text-slate-400">
          Skill synthesis, sealed benchmark evaluation, and promotion remain disabled until LLM brain acquisition.
        </p>
      </div>
      <button
        type="button"
        on:click={onOpenBrainModal}
        class="rounded-xl bg-gradient-to-r from-[#b58428] to-[#8f651b] dark:from-[#e3be75] dark:to-[#c29545] px-4 py-2 text-xs font-semibold text-white dark:text-[#090a0d] shrink-0"
      >
        Acquire Brain Key
      </button>
    </div>
  {/if}

  <div class="dsi-card rounded-2xl p-4 space-y-3">
    <form class="flex flex-col sm:flex-row gap-2.5" on:submit|preventDefault={submitPropose}>
      <input
        type="text"
        bind:value={gapObjective}
        disabled={!brainUnlocked}
        placeholder="Describe capability gap (Strategy reuses active skills before synthesis)..."
        aria-label="Capability gap objective"
        class="flex-1 rounded-xl border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-3.5 py-2 text-xs disabled:opacity-50"
      />
      <select
        id="suite-select"
        bind:value={suiteId}
        aria-label="Sealed benchmark suite"
        class="rounded-xl border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-3 py-2 text-xs font-mono"
      >
        <option value="inventory_reconciliation_v1">inventory_reconciliation_v1</option>
        <option value="inventory_reconciliation_v2">inventory_reconciliation_v2</option>
      </select>
      <button
        type="submit"
        disabled={!brainUnlocked || !gapObjective.trim()}
        class="rounded-xl bg-gradient-to-r from-[#b58428] to-[#8f651b] dark:from-[#e3be75] dark:to-[#c29545] px-4 py-2 text-xs font-semibold text-white dark:text-[#090a0d] disabled:opacity-40"
      >
        Synthesize Candidate
      </button>
    </form>

    {#if statusNote}
      <div class="rounded-xl bg-emerald-500/10 border border-emerald-500/30 px-3.5 py-2 text-xs text-emerald-700 dark:text-emerald-300">
        {statusNote}
      </div>
    {/if}
  </div>

  {#if skills.length === 0}
    <div class="dsi-card rounded-2xl p-8 text-center text-xs text-slate-500 dark:text-slate-400">
      No acquired capability packages yet — running as minimal seed (`S₀`).
    </div>
  {:else}
    <div class="grid grid-cols-1 @xl:grid-cols-2 gap-3.5 min-w-0">
      {#each skills as s (`${s.package_id}@${s.version}`)}
        <article class="dsi-card rounded-2xl p-4 flex flex-col justify-between gap-3">
          <div class="space-y-2">
            <div class="flex items-start justify-between gap-2">
              <div>
                <div class="text-xs font-semibold font-mono text-slate-900 dark:text-[#f1efe9]">
                  {s.package_id}@{s.version}
                </div>
                <div class="text-[10.5px] font-mono text-slate-500 dark:text-slate-400">
                  {s.kind}{#if s.content_hash} · sha256:{s.content_hash.slice(0, 12)}…{/if}
                </div>
              </div>
              <span class={`rounded-full border px-2.5 py-0.5 text-[10px] font-mono ${lifecycleClass(s.lifecycle_state)}`}>
                {s.lifecycle_state}
              </span>
            </div>
            <p class="text-xs text-slate-600 dark:text-slate-300 m-0 leading-relaxed">{s.description}</p>
          </div>

          <footer class="flex flex-wrap justify-end gap-2 pt-2 border-t dsi-hairline">
            {#if s.lifecycle_state === "candidate"}
              <button
                type="button"
                disabled={!brainUnlocked}
                on:click={() => onEvaluateSkill(s.package_id, s.version, suiteId)}
                class="rounded-lg border dsi-hairline px-3 py-1.5 text-[11px] font-semibold hover:border-sky-500/50 disabled:opacity-40"
              >
                Evaluate Sealed Suite
              </button>
            {/if}
            {#if s.lifecycle_state === "tested"}
              <button
                type="button"
                disabled={!brainUnlocked}
                on:click={() => onPromoteSkill(s.package_id, s.version)}
                class="rounded-lg bg-emerald-600 hover:bg-emerald-500 px-3 py-1.5 text-[11px] font-semibold text-white disabled:opacity-40"
              >
                Approve & Promote
              </button>
            {/if}
            {#if s.lifecycle_state === "active" && s.supersedes_version}
              <button
                type="button"
                on:click={() => onRollbackSkill(s.package_id)}
                class="rounded-lg border border-rose-500/40 bg-rose-500/10 px-3 py-1.5 text-[11px] font-semibold text-rose-700 dark:text-rose-300"
              >
                Rollback → {s.supersedes_version}
              </button>
            {/if}
          </footer>
        </article>
      {/each}
    </div>
  {/if}
</section>
