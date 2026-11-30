<script lang="ts">
  import type { BrainConfigSummary } from "../types";

  export let open = false;
  export let currentBrain: BrainConfigSummary | null = null;
  export let saving = false;
  export let errorMsg = "";
  export let onClose: () => void;
  export let onSave: (cfg: {
    provider: string;
    model: string;
    api_key: string;
    endpoint?: string;
  }) => Promise<void> | void;

  const PRESETS: Record<string, { label: string; models: string[]; hint: string }> = {
    gemini: {
      label: "Google Gemini",
      models: ["gemini-2.5-flash", "gemini-2.5-pro"],
      hint: "Uses x-goog-api-key header via Rust TLS broker.",
    },
    openai: {
      label: "OpenAI",
      models: ["gpt-4.1-mini", "gpt-4.1", "o4-mini"],
      hint: "Uses bearer auth over TLS confined to Rust.",
    },
    anthropic: {
      label: "Anthropic Claude",
      models: ["claude-sonnet-4-20250514", "claude-3-5-haiku-latest"],
      hint: "Uses x-api-key header confined to Rust broker.",
    },
    ollama: {
      label: "Ollama (Local)",
      models: ["qwen2.5:14b", "llama3.2", "mistral"],
      hint: "Local inference on 127.0.0.1:11434/v1; enter 'local' as key.",
    },
    mock_echo: {
      label: "Mock Echo (Verification)",
      models: ["mock-seed-v1"],
      hint: "Zero-network deterministic test brain for offline validation.",
    },
  };

  let provider = currentBrain?.provider ?? "gemini";
  let model = currentBrain?.model ?? "gemini-2.5-flash";
  let apiKey = "";
  let customEndpoint = "";
  let showEndpoint = false;

  function chooseProvider(p: string): void {
    provider = p;
    model = PRESETS[p]?.models[0] ?? "";
    if (p === "ollama" && !apiKey) {
      apiKey = "ollama-local";
    } else if (p !== "ollama" && apiKey === "ollama-local") {
      apiKey = "";
    }
  }

  async function handleSubmit(): Promise<void> {
    if (!model.trim() || !apiKey.trim()) return;
    await onSave({
      provider,
      model: model.trim(),
      api_key: apiKey.trim(),
      endpoint: customEndpoint.trim() || undefined,
    });
    apiKey = "";
  }
</script>

{#if open}
  <div
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/55 dark:bg-black/75 backdrop-blur-sm p-4"
    role="dialog"
    aria-modal="true"
    aria-label="Configure LLM Brain Vault"
  >
    <div class="w-full max-w-lg dsi-card rounded-2xl shadow-2xl p-6 space-y-5 max-h-[92vh] overflow-y-auto">
      <div class="flex items-start justify-between gap-4">
        <div>
          <p class="text-[10px] font-semibold uppercase tracking-[0.15em] text-amber-700 dark:text-[#dab166]">
            Keychain Sovereignty Gate
          </p>
          <h2 class="text-base font-semibold text-slate-900 dark:text-[#f1efe9] mt-0.5">
            {currentBrain ? "Update Cognitive Brain" : "Acquire Seed Brain Key"}
          </h2>
        </div>
        <button
          type="button"
          on:click={onClose}
          class="rounded-lg border dsi-hairline px-2.5 py-1 text-xs text-slate-500 hover:text-slate-900 dark:hover:text-white transition"
        >
          Close
        </button>
      </div>

      <div class="grid grid-cols-2 sm:grid-cols-3 gap-2">
        {#each Object.entries(PRESETS) as [id, meta]}
          <button
            type="button"
            on:click={() => chooseProvider(id)}
            class={`rounded-xl border px-3 py-2 text-left transition ${
              provider === id
                ? "border-amber-600/60 dark:border-[#dab166]/60 bg-amber-500/10 text-slate-900 dark:text-[#f1efe9]"
                : "dsi-hairline hover:bg-black/[0.03] dark:hover:bg-white/[0.03] text-slate-600 dark:text-slate-300"
            }`}
          >
            <div class="text-xs font-semibold">{meta.label}</div>
            <div class="text-[10px] font-mono opacity-75 truncate">{meta.models[0]}</div>
          </button>
        {/each}
      </div>

      <p class="text-[11px] text-slate-500 dark:text-slate-400">
        {PRESETS[provider]?.hint}
      </p>

      {#if errorMsg}
        <div
          role="alert"
          class="rounded-xl border border-rose-500/30 bg-rose-500/10 px-3 py-2 text-xs text-rose-700 dark:text-rose-300"
        >
          {errorMsg}
        </div>
      {/if}

      <form class="space-y-4" on:submit|preventDefault={handleSubmit}>
        <div>
          <label
            for="brain-model"
            class="block text-[11px] font-medium uppercase tracking-[0.1em] text-slate-500 dark:text-slate-400 mb-1.5"
          >
            Model Identifier
          </label>
          <input
            id="brain-model"
            type="text"
            bind:value={model}
            placeholder="Model ID"
            class="w-full rounded-xl border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-3 py-2 text-xs font-mono text-slate-900 dark:text-slate-100 focus:outline-none focus:ring-2 focus:ring-amber-600/40 dark:focus:ring-[#dab166]/40"
          />
          <div class="flex flex-wrap gap-1.5 mt-2">
            {#each PRESETS[provider]?.models ?? [] as presetModel}
              <button
                type="button"
                on:click={() => (model = presetModel)}
                class="rounded-md border dsi-hairline px-2 py-0.5 text-[10.5px] font-mono text-slate-600 dark:text-slate-300 hover:border-amber-600/50"
              >
                {presetModel}
              </button>
            {/each}
          </div>
        </div>

        <div>
          <label
            for="brain-key"
            class="block text-[11px] font-medium uppercase tracking-[0.1em] text-slate-500 dark:text-slate-400 mb-1.5"
          >
            API Credential (Rust-Only Keychain)
          </label>
          <input
            id="brain-key"
            type="password"
            bind:value={apiKey}
            placeholder="Paste API key — never exposed to Python worker or SQLite"
            class="w-full rounded-xl border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-3 py-2 text-xs font-mono text-slate-900 dark:text-slate-100 focus:outline-none focus:ring-2 focus:ring-amber-600/40 dark:focus:ring-[#dab166]/40"
          />
        </div>

        <div>
          <button
            type="button"
            on:click={() => (showEndpoint = !showEndpoint)}
            class="text-[11px] font-medium text-amber-700 dark:text-[#dab166] hover:underline"
          >
            {showEndpoint ? "Hide custom endpoint" : "Override provider endpoint (optional)"}
          </button>
          {#if showEndpoint}
            <input
              type="text"
              bind:value={customEndpoint}
              placeholder="Leave blank for verified provider default"
              class="mt-2 w-full rounded-xl border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-3 py-2 text-xs font-mono text-slate-900 dark:text-slate-100"
            />
          {/if}
        </div>

        <div class="rounded-xl dsi-card-subtle px-3.5 py-2.5 text-[11px] text-slate-600 dark:text-slate-400">
          Unlocking brain readiness transitions <span class="font-mono">dormant_no_brain</span> →
          <span class="font-mono text-emerald-700 dark:text-emerald-400">brain_acquired</span>, enabling
          cognitive reasoning, Transmutation, and Transfiguration.
        </div>

        <div class="flex justify-end gap-2 pt-1">
          <button
            type="button"
            on:click={onClose}
            class="rounded-xl border dsi-hairline px-4 py-2 text-xs font-medium text-slate-600 dark:text-slate-300 hover:bg-black/5 dark:hover:bg-white/5"
          >
            Cancel
          </button>
          <button
            type="submit"
            disabled={saving || !model.trim() || !apiKey.trim()}
            class="rounded-xl bg-gradient-to-r from-[#b58428] to-[#8f651b] dark:from-[#e3be75] dark:to-[#c29545] px-4 py-2 text-xs font-semibold text-white dark:text-[#090a0d] disabled:opacity-45 transition"
          >
            {saving ? "Storing in Keychain..." : "Verify & Unlock Seed"}
          </button>
        </div>
      </form>
    </div>
  </div>
{/if}
