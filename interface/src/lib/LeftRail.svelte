<script lang="ts">
  import SeedEmblem from "./SeedEmblem.svelte";
  import type { ConversationRow } from "./daemonClient";
  import type { BrainConfigSummary, RuntimeStatus, WorkspaceTab } from "../types";

  export let status: RuntimeStatus;
  export let brain: BrainConfigSummary | null = null;
  export let activeTab: WorkspaceTab;
  export let activeConvId: string;
  export let conversations: ConversationRow[] = [];
  export let pendingApprovalCount = 0;
  export let taskCount = 0;
  export let artifactCount = 0;
  export let skillCount = 0;
  export let instanceCount = 1;
  export let emblemState: "dormant" | "ready" | "halted" | "streaming" = "dormant";
  export let onSelectTab: (tab: WorkspaceTab) => void;
  export let onSelectConversation: (convId: string) => void;
  export let onNewChat: () => void;
  export let onOpenAdmin: () => void;
  export let onOpenBrain: () => void;

  let searchQuery = "";

  $: filteredConvs = conversations.filter((c) => {
    const q = searchQuery.trim().toLowerCase();
    if (!q) return true;
    return c.title.toLowerCase().includes(q) || c.conversation_id.toLowerCase().includes(q);
  });

  const ITEMS: { id: WorkspaceTab; label: string; icon: string }[] = [
    { id: "dialogue", label: "Mission Chat", icon: "◈" },
    { id: "operations", label: "Jobs & Tools", icon: "▣" },
    { id: "transfigure", label: "Artifacts & UI", icon: "❖" },
    { id: "evolution", label: "Skills & Sandbox", icon: "✦" },
    { id: "governance", label: "Plugins & Lineage", icon: "☍" },
    { id: "continuity", label: "Memory & Continuity", icon: "◎" },
  ];

  function countFor(id: WorkspaceTab): number | null {
    if (id === "operations") return taskCount;
    if (id === "transfigure") return artifactCount;
    if (id === "evolution") return skillCount;
    if (id === "governance") return instanceCount;
    return null;
  }
</script>

<aside
  class="w-60 shrink-0 h-full flex flex-col border-r dsi-hairline dsi-glass select-none overflow-hidden"
  aria-label="Mission Navigation and History"
>
  <div class="p-3.5 space-y-2.5">
    <button
      type="button"
      on:click={onNewChat}
      class="w-full rounded-xl border dsi-hairline dsi-card-subtle px-3 py-2 text-xs font-semibold text-slate-900 dark:text-white flex items-center justify-between hover:border-amber-600/45 dark:hover:border-[#e0b86b]/50 transition"
    >
      <span class="flex items-center gap-2">
        <span class="text-sm leading-none text-amber-700 dark:text-[#e0b86b]">+</span>
        New Mission
      </span>
      <span class="text-[10px] font-mono text-slate-400">⌘N</span>
    </button>

    <div class="relative">
      <input
        type="text"
        bind:value={searchQuery}
        placeholder="Search missions..."
        aria-label="Search conversation history"
        class="w-full rounded-xl border dsi-hairline bg-white/50 dark:bg-[#090d16]/60 pl-3 pr-7 py-1.5 text-xs text-slate-900 dark:text-slate-100 placeholder:text-slate-400 focus:outline-none focus:ring-1 focus:ring-amber-600/40"
      />
      {#if searchQuery}
        <button
          type="button"
          on:click={() => (searchQuery = "")}
          class="absolute right-2 top-1.5 text-[11px] text-slate-400 hover:text-slate-600"
        >
          ✕
        </button>
      {/if}
    </div>
  </div>

  <nav class="px-2.5 space-y-0.5" aria-label="Primary workspaces">
    {#each ITEMS as item (item.id)}
      {@const badge = countFor(item.id)}
      <button
        type="button"
        on:click={() => onSelectTab(item.id)}
        class={`w-full rounded-xl px-2.5 py-2 text-xs flex items-center justify-between transition ${
          activeTab === item.id
            ? "bg-amber-500/15 text-amber-900 dark:text-[#e0b86b] font-semibold border border-amber-600/35 dark:border-[#e0b86b]/40"
            : "text-slate-700 dark:text-slate-300 hover:bg-black/5 dark:hover:bg-white/[0.06]"
        }`}
      >
        <span class="flex items-center gap-2.5 truncate">
          <span class="w-4 text-center text-[12px] opacity-85 shrink-0">{item.icon}</span>
          <span class="truncate">{item.label}</span>
        </span>
        <span class="flex items-center gap-1">
          {#if item.id === "operations" && pendingApprovalCount > 0}
            <span class="rounded-full bg-amber-500 text-[#090a0d] px-1.5 text-[10px] font-bold dsi-tabular">
              {pendingApprovalCount}
            </span>
          {:else if badge !== null && badge > 0}
            <span class="text-[10.5px] font-mono text-slate-500 dark:text-slate-400 dsi-tabular">{badge}</span>
          {/if}
        </span>
      </button>
    {/each}
  </nav>

  <div class="px-4 pt-4 pb-1.5 flex items-center justify-between">
    <span class="text-[10px] font-semibold uppercase tracking-[0.14em] text-slate-500 dark:text-slate-400">
      History
    </span>
    <span class="text-[10px] font-mono text-slate-400">{filteredConvs.length}</span>
  </div>

  <div class="flex-1 overflow-y-auto px-2.5 space-y-0.5">
    {#if filteredConvs.length === 0}
      <p class="px-2.5 py-3 text-[11px] text-slate-500 dark:text-slate-400">
        {searchQuery ? "No matching missions." : "Primary Session ready."}
      </p>
    {:else}
      {#each filteredConvs as c (c.conversation_id)}
        <button
          type="button"
          on:click={() => onSelectConversation(c.conversation_id)}
          class={`w-full text-left rounded-xl px-2.5 py-1.5 text-xs truncate transition ${
            activeTab === "dialogue" && activeConvId === c.conversation_id
              ? "bg-black/[0.06] dark:bg-white/[0.09] font-medium text-slate-900 dark:text-white"
              : "text-slate-600 dark:text-slate-400 hover:bg-black/[0.04] dark:hover:bg-white/[0.05]"
          }`}
        >
          {c.title}
        </button>
      {/each}
    {/if}
  </div>

  <div class="p-3 border-t dsi-hairline space-y-2">
    {#if status.brain_readiness === "dormant_no_brain"}
      <button
        type="button"
        on:click={onOpenBrain}
        class="w-full rounded-xl bg-gradient-to-r from-[#b58428] to-[#8f651b] dark:from-[#e3be75] dark:to-[#c29545] px-3 py-1.5 text-[11px] font-semibold text-white dark:text-[#090a0d] shadow-md hover:brightness-105 transition"
      >
        + Connect LLM Brain
      </button>
    {/if}

    <button
      type="button"
      on:click={onOpenAdmin}
      class="w-full rounded-xl dsi-card-subtle px-2.5 py-2 flex items-center justify-between gap-2 hover:bg-black/5 dark:hover:bg-white/5 transition"
    >
      <div class="flex items-center gap-2 min-w-0">
        <SeedEmblem state={emblemState} size={26} />
        <div class="min-w-0 text-left">
          <div class="text-xs font-semibold truncate text-slate-900 dark:text-white">{status.agent_id}</div>
          <div class="text-[10px] font-mono text-slate-500 dark:text-slate-400 truncate">
            {brain ? `${brain.provider} · ${brain.model}` : `DNA v${status.dna_version} · Dormant`}
          </div>
        </div>
      </div>
      <span class="text-xs text-slate-500 dark:text-slate-400">⚙</span>
    </button>
  </div>
</aside>
