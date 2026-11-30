<script lang="ts">
  import SeedEmblem from "./SeedEmblem.svelte";
  import type { DaemonConnection } from "./daemonClient";

  export let conn: DaemonConnection;
  export let errorBanner = "";
  export let theme: "dark" | "light" = "dark";
  export let onConnect: () => void;
  export let onToggleTheme: () => void;

  let showToken = false;
  let connecting = false;

  async function handleSubmit(): Promise<void> {
    connecting = true;
    try {
      await onConnect();
    } finally {
      connecting = false;
    }
  }
</script>

<div class="min-h-screen dsi-canvas-bg flex flex-col items-center justify-center p-5 sm:p-8">
  <div class="w-full max-w-md dsi-card rounded-2xl shadow-2xl shadow-black/20 dark:shadow-black/60 p-6 sm:p-8 transition-colors">
    <div class="flex items-start justify-between gap-4 mb-6">
      <div class="flex items-center gap-3.5">
        <SeedEmblem state="dormant" size={40} />
        <div>
          <p class="text-[10px] font-semibold uppercase tracking-[0.16em] text-amber-700 dark:text-[#dab166]">
            AAWDS v0.2 · TAGOF v1.4
          </p>
          <h1 class="text-lg font-semibold tracking-tight text-slate-900 dark:text-[#f1efe9]">
            Agent-DSI Runtime Vault
          </h1>
        </div>
      </div>

      <button
        type="button"
        on:click={onToggleTheme}
        class="rounded-lg border dsi-hairline px-2.5 py-1.5 text-xs font-medium text-slate-600 dark:text-slate-300 hover:bg-black/5 dark:hover:bg-white/5 transition"
        aria-label="Toggle light or dark theme"
      >
        {theme === "dark" ? "Light" : "Dark"}
      </button>
    </div>

    <p class="text-xs leading-relaxed text-slate-600 dark:text-slate-400 mb-6">
      Establish an authenticated local control membrane session with your protected Rust daemon.
      Raw credentials never leave your OS credential store.
    </p>

    {#if errorBanner}
      <div
        role="alert"
        class="mb-4 rounded-xl border border-rose-500/30 bg-rose-500/10 px-3.5 py-2.5 text-xs text-rose-700 dark:text-rose-300"
      >
        {errorBanner}
      </div>
    {/if}

    <form class="space-y-4" on:submit|preventDefault={handleSubmit}>
      <div>
        <label
          for="pair-addr"
          class="block text-[11px] font-medium uppercase tracking-[0.1em] text-slate-500 dark:text-slate-400 mb-1.5"
        >
          Daemon Endpoint
        </label>
        <input
          id="pair-addr"
          type="text"
          bind:value={conn.addr}
          placeholder="127.0.0.1:47100"
          class="w-full rounded-xl border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-3.5 py-2.5 text-sm font-mono text-slate-900 dark:text-slate-100 placeholder:text-slate-400 focus:outline-none focus:ring-2 focus:ring-amber-600/40 dark:focus:ring-[#dab166]/40"
        />
      </div>

      <div>
        <div class="flex items-center justify-between mb-1.5">
          <label
            for="pair-token"
            class="block text-[11px] font-medium uppercase tracking-[0.1em] text-slate-500 dark:text-slate-400"
          >
            Bearer Session Token
          </label>
          <button
            type="button"
            on:click={() => (showToken = !showToken)}
            class="text-[11px] font-medium text-amber-700 dark:text-[#dab166] hover:underline"
          >
            {showToken ? "Hide" : "Reveal"}
          </button>
        </div>
        {#if showToken}
          <input
            id="pair-token"
            type="text"
            bind:value={conn.token}
            placeholder="Paste 64-char token from daemon.token"
            class="w-full rounded-xl border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-3.5 py-2.5 text-xs font-mono text-slate-900 dark:text-slate-100 placeholder:text-slate-400 focus:outline-none focus:ring-2 focus:ring-amber-600/40 dark:focus:ring-[#dab166]/40"
          />
        {:else}
          <input
            id="pair-token"
            type="password"
            bind:value={conn.token}
            placeholder="Paste 64-char token from daemon.token"
            class="w-full rounded-xl border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-3.5 py-2.5 text-sm font-mono text-slate-900 dark:text-slate-100 placeholder:text-slate-400 focus:outline-none focus:ring-2 focus:ring-amber-600/40 dark:focus:ring-[#dab166]/40"
          />
        {/if}
      </div>

      <button
        type="submit"
        disabled={connecting || !conn.addr.trim() || !conn.token.trim()}
        class="w-full rounded-xl bg-gradient-to-r from-[#b58428] to-[#8f651b] dark:from-[#e3be75] dark:to-[#c29545] px-4 py-2.5 text-sm font-semibold text-white dark:text-[#090a0d] shadow-lg shadow-amber-900/15 dark:shadow-black/40 hover:brightness-105 disabled:opacity-45 disabled:cursor-not-allowed transition"
      >
        {connecting ? "Verifying Membrane..." : "Establish Authenticated Session"}
      </button>
    </form>

    <div class="mt-6 rounded-xl dsi-card-subtle px-3.5 py-3 text-[11px] text-slate-600 dark:text-slate-400 space-y-1">
      <div class="font-medium text-slate-800 dark:text-slate-200">Local Key Location</div>
      <div class="font-mono text-[10.5px] break-all opacity-90">
        agent-dsi-data/daemon.addr · agent-dsi-data/daemon.token
      </div>
    </div>
  </div>
</div>
