<script lang="ts">
  import type { BrainConfigSummary, RuntimeStatus } from "../types";

  export let open = false;
  export let theme: "dark" | "light" = "dark";
  export let status: RuntimeStatus;
  export let brain: BrainConfigSummary | null = null;
  export let halted = false;
  export let auditVerified = true;
  export let auditCount = 0;
  export let totalUsageUsd = 0;
  export let maxBudgetUsd = 10;
  export let voiceSpeakEnabled = false;
  export let onClose: () => void;
  export let onToggleTheme: () => void;
  export let onToggleVoiceSpeak: () => void;
  export let onOpenBrainModal: () => void;
  export let onDiscover: () => void;
  export let onBackup: () => void;
  export let onExport: () => void;
  export let onHalt: () => void;
  export let onResume: () => void;
</script>

{#if open}
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 dark:bg-black/70 backdrop-blur-md p-4"
    role="dialog"
    aria-modal="true"
    aria-label="Admin and Environment Settings"
  >
    <div class="w-full max-w-xl dsi-card rounded-3xl p-6 space-y-5 max-h-[90vh] overflow-y-auto">
      <div class="flex items-start justify-between gap-4 border-b dsi-hairline pb-3.5">
        <div>
          <p class="text-[10px] font-semibold uppercase tracking-[0.15em] text-amber-700 dark:text-[#e0b86b]">
            System Administration & Environment
          </p>
          <h2 class="text-base font-semibold text-slate-900 dark:text-white mt-0.5">
            {status.agent_id} Control Vault
          </h2>
        </div>
        <button
          type="button"
          on:click={onClose}
          class="rounded-xl border dsi-hairline px-3 py-1 text-xs font-medium hover:bg-black/5 dark:hover:bg-white/5"
        >
          Done
        </button>
      </div>

      <div class="grid grid-cols-1 sm:grid-cols-2 gap-3 text-xs">
        <div class="dsi-card-subtle rounded-2xl p-4 space-y-2">
          <div class="text-[10.5px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
            Appearance & Voice
          </div>
          <div class="flex items-center justify-between">
            <span>Interface Theme</span>
            <button
              type="button"
              on:click={onToggleTheme}
              class="rounded-xl border dsi-hairline px-3 py-1 font-medium hover:bg-black/5 dark:hover:bg-white/5"
            >
              {theme === "dark" ? "☾ Dark Obsidian" : "☀ Light Porcelain"}
            </button>
          </div>
          <div class="flex items-center justify-between">
            <span>Auto Voice Read-Aloud</span>
            <button
              type="button"
              on:click={onToggleVoiceSpeak}
              class={`rounded-xl px-3 py-1 font-medium ${
                voiceSpeakEnabled
                  ? "bg-sky-500/20 text-sky-700 dark:text-sky-300 border border-sky-500/40"
                  : "border dsi-hairline"
              }`}
            >
              {voiceSpeakEnabled ? "Enabled" : "Muted"}
            </button>
          </div>
        </div>

        <div class="dsi-card-subtle rounded-2xl p-4 space-y-2">
          <div class="text-[10.5px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
            LLM Brain & Keychain
          </div>
          <div class="font-mono text-[11px] truncate text-slate-700 dark:text-slate-200">
            {brain ? `${brain.provider} · ${brain.model}` : "No LLM Key Configured"}
          </div>
          <button
            type="button"
            on:click={() => { onClose(); onOpenBrainModal(); }}
            class="w-full rounded-xl bg-gradient-to-r from-[#b58428] to-[#8f651b] dark:from-[#e3be75] dark:to-[#c29545] px-3 py-1.5 text-xs font-semibold text-white dark:text-[#090a0d]"
          >
            {brain ? "Switch LLM Provider / Key" : "Configure Brain Key"}
          </button>
        </div>
      </div>

      <div class="dsi-card-subtle rounded-2xl p-4 space-y-3 text-xs">
        <div class="flex items-center justify-between">
          <span class="text-[10.5px] font-semibold uppercase tracking-[0.12em] text-slate-500 dark:text-slate-400">
            Runtime Telemetry & Sovereignty
          </span>
          <span class="font-mono text-[11px] text-emerald-700 dark:text-emerald-400">
            {auditVerified ? `✓ ${auditCount} Hash-Chained Events` : "✕ Audit Alert"}
          </span>
        </div>
        <div class="grid grid-cols-3 gap-2 font-mono text-[11px]">
          <div class="rounded-xl border dsi-hairline p-2.5">
            <div class="text-slate-500 text-[10px]">DNA Version</div>
            <div class="font-semibold mt-0.5">{status.dna_version} ({status.dna_files_verified} .md)</div>
          </div>
          <div class="rounded-xl border dsi-hairline p-2.5">
            <div class="text-slate-500 text-[10px]">Spend / Ceiling</div>
            <div class="font-semibold mt-0.5">${totalUsageUsd.toFixed(3)} / ${maxBudgetUsd}</div>
          </div>
          <div class="rounded-xl border dsi-hairline p-2.5">
            <div class="text-slate-500 text-[10px]">Readiness</div>
            <div class="font-semibold mt-0.5">{status.brain_readiness === "brain_acquired" ? "Active" : "Dormant"}</div>
          </div>
        </div>

        <div class="flex flex-wrap gap-2 pt-1">
          <button
            type="button"
            on:click={onDiscover}
            class="rounded-xl border dsi-hairline px-3 py-1.5 font-medium hover:bg-black/5 dark:hover:bg-white/5"
          >
            Rescan Environment
          </button>
          <button
            type="button"
            on:click={onBackup}
            class="rounded-xl border dsi-hairline px-3 py-1.5 font-medium hover:bg-black/5 dark:hover:bg-white/5"
          >
            Backup Snapshot
          </button>
          <button
            type="button"
            on:click={onExport}
            class="rounded-xl border dsi-hairline px-3 py-1.5 font-medium hover:bg-black/5 dark:hover:bg-white/5"
          >
            Export Bundle
          </button>
          {#if halted}
            <button
              type="button"
              on:click={onResume}
              class="ml-auto rounded-xl bg-emerald-600 px-3.5 py-1.5 font-semibold text-white"
            >
              Resume Seed
            </button>
          {:else}
            <button
              type="button"
              on:click={onHalt}
              class="ml-auto rounded-xl border border-rose-500/45 bg-rose-500/12 px-3.5 py-1.5 font-semibold text-rose-700 dark:text-rose-300"
            >
              Emergency Halt (AGT-09)
            </button>
          {/if}
        </div>
      </div>
    </div>
  </div>
{/if}
