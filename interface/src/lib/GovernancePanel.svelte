<script lang="ts">
  import MarkdownPreview from "./MarkdownPreview.svelte";
  import type { AuditEntryRow, InstanceRow } from "./daemonClient";
  import type { DnaDocument } from "../types";

  export let dnaDocuments: DnaDocument[] = [];
  export let auditLog: AuditEntryRow[] = [];
  export let auditVerified = true;
  export let instances: InstanceRow[] = [];
  export let brainUnlocked = false;
  export let lineageNote = "";
  export let onRefreshGovernance: () => void;
  export let onPropagate: (childId: string, budgetUsd: number) => void;
  export let onHalt: (agentId: string) => void;

  let subTab: "dna" | "audit" | "lineage" = "dna";
  let dnaViewMode: "preview" | "raw" = "preview";
  let selectedDocName = "";
  let childId = "agent-branch-01";
  let budgetUsd = 2.0;

  $: activeDoc =
    dnaDocuments.find((d) => d.filename === selectedDocName) ?? dnaDocuments[0] ?? null;

  function submitPropagate(): void {
    if (!childId.trim() || !brainUnlocked) return;
    onPropagate(childId.trim(), Number(budgetUsd) || 1.0);
  }
</script>

<section class="space-y-4" aria-label="Digital DNA, Audit Ledger, and Banyan Lineage">
  <div class="dsi-card rounded-2xl p-3 flex flex-wrap items-center justify-between gap-3">
    <div class="flex flex-wrap gap-1.5">
      <button
        type="button"
        on:click={() => (subTab = "dna")}
        class={`rounded-xl px-3.5 py-1.5 text-xs font-semibold transition ${
          subTab === "dna"
            ? "bg-amber-500/15 text-amber-800 dark:text-[#dab166] border border-amber-600/40"
            : "text-slate-600 dark:text-slate-300 hover:bg-black/5 dark:hover:bg-white/5"
        }`}
      >
        Digital DNA ({dnaDocuments.length} .md)
      </button>
      <button
        type="button"
        on:click={() => (subTab = "audit")}
        class={`rounded-xl px-3.5 py-1.5 text-xs font-semibold transition ${
          subTab === "audit"
            ? "bg-amber-500/15 text-amber-800 dark:text-[#dab166] border border-amber-600/40"
            : "text-slate-600 dark:text-slate-300 hover:bg-black/5 dark:hover:bg-white/5"
        }`}
      >
        Audit Chain ({auditLog.length})
      </button>
      <button
        type="button"
        on:click={() => (subTab = "lineage")}
        class={`rounded-xl px-3.5 py-1.5 text-xs font-semibold transition ${
          subTab === "lineage"
            ? "bg-amber-500/15 text-amber-800 dark:text-[#dab166] border border-amber-600/40"
            : "text-slate-600 dark:text-slate-300 hover:bg-black/5 dark:hover:bg-white/5"
        }`}
      >
        Banyan Lineage ({instances.length})
      </button>
    </div>

    <button
      type="button"
      on:click={onRefreshGovernance}
      class="rounded-xl border dsi-hairline px-3 py-1.5 text-[11px] font-medium hover:bg-black/5 dark:hover:bg-white/5"
    >
      Verify Integrity
    </button>
  </div>

  {#if subTab === "dna"}
    <div class="grid grid-cols-1 @2xl:grid-cols-12 gap-4 min-w-0">
      <div class="@2xl:col-span-4 min-w-0 dsi-card rounded-2xl p-4 space-y-2">
        <div class="text-[10.5px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
          Read-Only Developmental Blueprints
        </div>
        {#if dnaDocuments.length === 0}
          <p class="text-xs text-slate-500 py-4">Click Verify Integrity to load `.md` blueprints.</p>
        {:else}
          <div class="grid grid-cols-1 @md:grid-cols-2 @2xl:grid-cols-1 gap-1.5">
            {#each dnaDocuments as doc (doc.filename)}
              <button
                type="button"
                on:click={() => (selectedDocName = doc.filename)}
                class={`w-full min-w-0 text-left rounded-xl border px-3 py-2 transition ${
                  activeDoc?.filename === doc.filename
                    ? "border-amber-600/60 dark:border-[#dab166]/60 bg-amber-500/10"
                    : "dsi-hairline hover:bg-black/[0.02] dark:hover:bg-white/[0.02]"
                }`}
              >
                <div class="flex items-center justify-between gap-2 text-xs font-mono font-semibold min-w-0">
                  <span class="truncate">{doc.filename}</span>
                  <span class="shrink-0 text-[9.5px] uppercase tracking-wider text-emerald-700 dark:text-emerald-400">
                    SEALED
                  </span>
                </div>
                <div class="text-[10px] font-mono text-slate-500 dark:text-slate-400 mt-0.5 truncate">
                  {doc.sha256.slice(0, 14)}… · {doc.bytes} B
                </div>
              </button>
            {/each}
          </div>
        {/if}
      </div>

      <div class="@2xl:col-span-8 min-w-0 dsi-card rounded-2xl p-5 space-y-3 overflow-hidden">
        {#if activeDoc}
          <div class="flex flex-wrap items-center justify-between gap-2 pb-3 border-b dsi-hairline min-w-0">
            <div class="min-w-0 flex-1">
              <h3 class="text-sm font-semibold font-mono text-slate-900 dark:text-[#f1efe9] truncate">{activeDoc.filename}</h3>
              <div class="text-[10.5px] font-mono text-slate-500 dark:text-slate-400 break-all">
                SHA-256: {activeDoc.sha256}
              </div>
            </div>
            <div class="flex items-center gap-2">
              <div class="inline-flex rounded-lg border dsi-hairline p-0.5 text-[10.5px]">
                <button
                  type="button"
                  on:click={() => (dnaViewMode = "preview")}
                  class={`rounded-md px-2 py-0.5 font-medium ${
                    dnaViewMode === "preview"
                      ? "bg-amber-500/20 text-amber-800 dark:text-[#e0b86b]"
                      : "text-slate-500 dark:text-slate-400"
                  }`}
                >
                  Preview
                </button>
                <button
                  type="button"
                  on:click={() => (dnaViewMode = "raw")}
                  class={`rounded-md px-2 py-0.5 font-medium font-mono ${
                    dnaViewMode === "raw"
                      ? "bg-amber-500/20 text-amber-800 dark:text-[#e0b86b]"
                      : "text-slate-500 dark:text-slate-400"
                  }`}
                >
                  Raw .md
                </button>
              </div>
              <span class="rounded-full bg-emerald-500/15 border border-emerald-500/30 px-2.5 py-0.5 text-[10px] font-mono text-emerald-700 dark:text-emerald-300">
                v{activeDoc.version} Verified
              </span>
            </div>
          </div>
          <div class="max-h-[480px] overflow-y-auto pr-1">
            {#if dnaViewMode === "preview"}
              <MarkdownPreview content={activeDoc.content} />
            {:else}
              <pre class="text-xs font-mono leading-relaxed text-slate-700 dark:text-slate-200 whitespace-pre-wrap m-0">{activeDoc.content}</pre>
            {/if}
          </div>
        {:else}
          <p class="text-xs text-slate-500 py-8 text-center">Select a Markdown blueprint to inspect.</p>
        {/if}
      </div>
    </div>
  {:else if subTab === "audit"}
    <div class="dsi-card rounded-2xl p-5 space-y-3">
      <div class="flex items-center justify-between">
        <h3 class="text-[11px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
          Cryptographic Hash-Chained Audit Ledger (LOG-01 / LOG-02)
        </h3>
        <span
          class={`rounded-full border px-2.5 py-0.5 text-[10.5px] font-mono ${
            auditVerified
              ? "border-emerald-500/40 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300"
              : "border-rose-500/40 bg-rose-500/10 text-rose-700 dark:text-rose-300"
          }`}
        >
          {auditVerified ? "Chain Verified" : "Integrity Violation"}
        </span>
      </div>

      <div class="overflow-x-auto rounded-xl border dsi-hairline">
        <table class="w-full text-left border-collapse text-xs">
          <thead class="dsi-card-subtle text-[10.5px] uppercase tracking-wider text-slate-500 dark:text-slate-400">
            <tr>
              <th class="px-3 py-2 border-b dsi-hairline">Seq</th>
              <th class="px-3 py-2 border-b dsi-hairline">Actor</th>
              <th class="px-3 py-2 border-b dsi-hairline">Event</th>
              <th class="px-3 py-2 border-b dsi-hairline">Summary</th>
              <th class="px-3 py-2 border-b dsi-hairline">Entry Hash</th>
            </tr>
          </thead>
          <tbody class="divide-y dsi-hairline">
            {#each auditLog as row (row.seq)}
              <tr class="hover:bg-black/[0.02] dark:hover:bg-white/[0.02]">
                <td class="px-3 py-2 font-mono text-[11px] dsi-tabular">#{row.seq}</td>
                <td class="px-3 py-2 font-mono text-[11px] text-amber-700 dark:text-[#dab166]">{row.actor}</td>
                <td class="px-3 py-2 font-mono text-[11px]">{row.event_type}</td>
                <td class="px-3 py-2 font-mono text-[10.5px] text-slate-500 dark:text-slate-400 max-w-xs truncate">
                  {row.summary_json}
                </td>
                <td class="px-3 py-2 font-mono text-[10.5px] text-slate-500 dark:text-slate-400">
                  {row.entry_hash.slice(0, 12)}…
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </div>
  {:else}
    <div class="space-y-4">
      <form class="dsi-card rounded-2xl p-4 flex flex-wrap gap-2.5 items-center" on:submit|preventDefault={submitPropagate}>
        <input
          type="text"
          bind:value={childId}
          disabled={!brainUnlocked}
          placeholder="Descendant agent ID..."
          aria-label="Child agent ID"
          class="flex-1 min-w-[180px] rounded-xl border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-3 py-2 text-xs font-mono disabled:opacity-50"
        />
        <input
          type="number"
          bind:value={budgetUsd}
          step="0.5"
          min="0.5"
          disabled={!brainUnlocked}
          aria-label="Budget USD"
          class="w-28 rounded-xl border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-3 py-2 text-xs font-mono disabled:opacity-50"
        />
        <button
          type="submit"
          disabled={!brainUnlocked}
          class="rounded-xl bg-gradient-to-r from-[#b58428] to-[#8f651b] dark:from-[#e3be75] dark:to-[#c29545] px-4 py-2 text-xs font-semibold text-white dark:text-[#090a0d] disabled:opacity-40"
        >
          Propagate Authorized Child
        </button>
      </form>

      {#if lineageNote}
        <div class="rounded-xl border border-emerald-500/30 bg-emerald-500/10 px-4 py-2 text-xs text-emerald-700 dark:text-emerald-300">
          {lineageNote}
        </div>
      {/if}

      <div class="grid grid-cols-1 @xl:grid-cols-2 gap-3.5 min-w-0">
        {#each instances as inst (inst.agent_id)}
          {@const pct = inst.lineage_budget_usd > 0 ? Math.min(100, (inst.spent_budget_usd / inst.lineage_budget_usd) * 100) : 0}
          <article class="dsi-card rounded-2xl p-4 space-y-3">
            <div class="flex items-start justify-between gap-2">
              <div>
                <div class="text-xs font-semibold font-mono">{inst.agent_id}</div>
                <div class="text-[11px] font-mono text-slate-500 dark:text-slate-400">
                  Parent: {inst.parent_agent_id ?? "root"} · Depth {inst.generation_depth}/{inst.max_depth}
                </div>
              </div>
              <span
                class={`rounded-full border px-2.5 py-0.5 text-[10px] font-mono ${
                  inst.status === "active"
                    ? "border-emerald-500/40 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300"
                    : "border-rose-500/40 bg-rose-500/10 text-rose-700 dark:text-rose-300"
                }`}
              >
                {inst.status}
              </span>
            </div>

            <div class="space-y-1">
              <div class="flex justify-between text-[10.5px] font-mono text-slate-500 dark:text-slate-400">
                <span>Lineage Allocation</span>
                <span>${inst.spent_budget_usd.toFixed(2)} / ${inst.lineage_budget_usd.toFixed(2)}</span>
              </div>
              <div class="h-1.5 rounded-full bg-black/10 dark:bg-white/10 overflow-hidden">
                <div class="h-full rounded-full bg-amber-600 dark:bg-[#dab166]" style="width: {pct}%"></div>
              </div>
            </div>

            {#if inst.status === "active" && inst.parent_agent_id}
              <div class="flex justify-end pt-1">
                <button
                  type="button"
                  on:click={() => onHalt(inst.agent_id)}
                  class="rounded-lg border border-rose-500/40 bg-rose-500/10 px-3 py-1 text-[11px] font-semibold text-rose-700 dark:text-rose-300"
                >
                  Halt Subtree (AGT-09)
                </button>
              </div>
            {/if}
          </article>
        {/each}
      </div>
    </div>
  {/if}
</section>
