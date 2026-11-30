<script lang="ts">
  import SchemaRenderer from "./SchemaRenderer.svelte";
  import type { ViewSpec } from "../types";

  export let brainUnlocked = false;
  export let activeView: ViewSpec | null = null;
  export let actorRole: "owner" | "read_only" = "owner";
  export let onRenderIntent: (intent: string) => void;
  export let onAction: (actionId: string, values: Record<string, string>) => void;
  export let onContract: () => void;
  export let onOpenBrainModal: () => void;

  let customIntent = "parameter_form";
</script>

<section class="space-y-4" aria-label="Adaptive Transfiguration Studio">
  {#if !brainUnlocked}
    <div class="dsi-card rounded-2xl p-8 text-center space-y-3">
      <div class="text-[10.5px] font-semibold uppercase tracking-[0.15em] text-amber-700 dark:text-[#dab166]">
        Transfiguration Gated
      </div>
      <h3 class="text-base font-semibold text-slate-900 dark:text-[#f1efe9]">
        Bounded Workspace Generation Awaits Brain Acquisition
      </h3>
      <p class="text-xs text-slate-500 dark:text-slate-400 max-w-md mx-auto">
        The membrane enforces schema-checked declarative UIs (`contracts/interface.schema.json`) with pre-registered Rust action bindings. Acquire a brain key to synthesize custom views.
      </p>
      <button
        type="button"
        on:click={onOpenBrainModal}
        class="rounded-xl bg-gradient-to-r from-[#b58428] to-[#8f651b] dark:from-[#e3be75] dark:to-[#c29545] px-4 py-2 text-xs font-semibold text-white dark:text-[#090a0d]"
      >
        Acquire Brain Key
      </button>
    </div>
  {:else}
    <div class="dsi-card rounded-2xl p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
      <div class="flex flex-wrap items-center gap-2 flex-1">
        <button
          type="button"
          on:click={() => onRenderIntent("parameter_form")}
          class="rounded-xl border dsi-hairline px-3 py-1.5 text-xs font-medium hover:border-amber-600/50 dark:hover:border-[#dab166]/50 transition"
        >
          Parameter Form
        </button>
        <button
          type="button"
          on:click={() => onRenderIntent("inventory_exceptions")}
          class="rounded-xl border dsi-hairline px-3 py-1.5 text-xs font-medium hover:border-amber-600/50 dark:hover:border-[#dab166]/50 transition"
        >
          Reconciliation Matrix
        </button>
        <form
          class="flex items-center gap-1.5 flex-1 min-w-[200px]"
          on:submit|preventDefault={() => customIntent.trim() && onRenderIntent(customIntent.trim())}
        >
          <input
            type="text"
            bind:value={customIntent}
            placeholder="Custom view intent..."
            aria-label="Transfiguration intent"
            class="flex-1 rounded-xl border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-3 py-1.5 text-xs font-mono"
          />
          <button
            type="submit"
            class="rounded-xl bg-gradient-to-r from-[#b58428] to-[#8f651b] dark:from-[#e3be75] dark:to-[#c29545] px-3 py-1.5 text-xs font-semibold text-white dark:text-[#090a0d]"
          >
            Transfigure
          </button>
        </form>
      </div>

      <div class="flex items-center gap-2 shrink-0">
        <select
          bind:value={actorRole}
          aria-label="View authority role"
          class="rounded-xl border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-2.5 py-1.5 text-xs"
        >
          <option value="owner">Authority: Owner</option>
          <option value="read_only">Authority: Read-Only</option>
        </select>
        {#if activeView}
          <button
            type="button"
            on:click={onContract}
            class="rounded-xl border dsi-hairline px-3 py-1.5 text-xs font-medium hover:bg-black/5 dark:hover:bg-white/5"
          >
            Contract View
          </button>
        {/if}
      </div>
    </div>

    {#if activeView}
      <SchemaRenderer spec={activeView} {onAction} />
    {:else}
      <div class="dsi-card rounded-2xl p-8 text-center space-y-1.5">
        <p class="text-sm font-medium text-slate-700 dark:text-slate-300">No Active Transfigured Surface</p>
        <p class="text-xs text-slate-500 dark:text-slate-400">
          Select a declarative blueprint above to transfigure the membrane on demand.
        </p>
      </div>
    {/if}
  {/if}
</section>
