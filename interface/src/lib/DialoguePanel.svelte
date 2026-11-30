<script lang="ts">
  import MarkdownPreview from "./MarkdownPreview.svelte";
  import SeedEmblem from "./SeedEmblem.svelte";
  import type { ApprovalRow, ChatMessageRow } from "./daemonClient";
  import type { BrainConfigSummary, DiagnosticBubble, RuntimeStatus } from "../types";

  export let status: RuntimeStatus;
  export let brain: BrainConfigSummary | null = null;
  export let messages: ChatMessageRow[] = [];
  export let diagnostics: DiagnosticBubble[] = [];
  export let pendingApprovals: ApprovalRow[] = [];
  export let halted = false;
  export let streaming = false;
  export let streamingDraft = "";
  export let onSend: (content: string, mode: "chat" | "task" | "transfigure") => Promise<void> | void;
  export let onStopStream: () => void;
  export let onOpenBrainModal: () => void;
  export let onRunDiagnostic: (kind: "nutrients" | "dna" | "sandbox") => void;
  export let onDecision: (approvalId: string, approved: boolean) => void;
  export let onSpeakText: (text: string) => void;

  let draft = "";
  let composerMode: "chat" | "task" | "transfigure" = "chat";
  let showQuickMenu = false;
  let expandedDiagnostics: Record<string, boolean> = {};
  let listening = false;
  let voiceNotice = "";

  $: brainReady = status.brain_readiness === "brain_acquired";

  async function handleSubmit(): Promise<void> {
    const text = draft.trim();
    if (!text) return;
    if (composerMode === "chat" && !brainReady) {
      onOpenBrainModal();
      return;
    }
    if (halted || streaming) return;
    draft = "";
    showQuickMenu = false;
    await onSend(text, composerMode);
  }

  function toggleVoiceDictation(): void {
    voiceNotice = "";
    const w = window as unknown as {
      SpeechRecognition?: new () => {
        lang: string;
        interimResults: boolean;
        onresult: (ev: { results: ArrayLike<ArrayLike<{ transcript: string }>> }) => void;
        onerror: (ev: { error: string }) => void;
        onend: () => void;
        start: () => void;
        stop: () => void;
      };
      webkitSpeechRecognition?: new () => {
        lang: string;
        interimResults: boolean;
        onresult: (ev: { results: ArrayLike<ArrayLike<{ transcript: string }>> }) => void;
        onerror: (ev: { error: string }) => void;
        onend: () => void;
        start: () => void;
        stop: () => void;
      };
    };
    const Rec = w.SpeechRecognition ?? w.webkitSpeechRecognition;
    if (!Rec) {
      voiceNotice = "Web Speech recognition is unavailable in this browser host.";
      return;
    }
    const rec = new Rec();
    rec.lang = "en-US";
    rec.interimResults = false;
    listening = true;
    rec.onresult = (ev) => {
      const spoken = ev.results?.[0]?.[0]?.transcript ?? "";
      if (spoken) {
        draft = draft ? `${draft} ${spoken}` : spoken;
      }
    };
    rec.onerror = (ev) => {
      listening = false;
      voiceNotice = `Mic unavailable (${ev.error}).`;
    };
    rec.onend = () => {
      listening = false;
    };
    rec.start();
  }

  function formatTime(ms: number): string {
    return new Date(ms).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  }

  function parseProvenance(raw?: string | null): string {
    if (!raw) return "";
    try {
      const obj = JSON.parse(raw) as { provider?: string; model?: string; cancelled?: boolean };
      if (obj.cancelled) return "cancelled";
      return [obj.provider, obj.model].filter(Boolean).join(" · ");
    } catch {
      return "";
    }
  }
</script>

<div class="flex flex-col h-full min-h-0" aria-label="Conversational Workspace">
  <div class="flex-1 overflow-y-auto px-4 sm:px-8 py-5 space-y-5">
    {#if messages.length === 0 && diagnostics.length === 0 && !streaming}
      <div class="max-w-xl mx-auto my-6 sm:my-10 dsi-card rounded-3xl p-6 sm:p-8 text-center space-y-5">
        <div class="flex justify-center">
          <SeedEmblem state={brainReady ? "ready" : "dormant"} size={50} />
        </div>
        <div class="space-y-2">
          <p class="text-[10.5px] font-semibold uppercase tracking-[0.16em] text-amber-700 dark:text-[#e0b86b]">
            {brainReady ? "Brain Acquired · Sovereign Seed Active" : "DNA Germinated · Brain Required"}
          </p>
          <h2 class="text-xl font-semibold tracking-tight text-slate-900 dark:text-white">
            {brainReady ? "Assign a Mission or Ask Anything" : "Agent-DSI Ready to Awaken"}
          </h2>
          <p class="text-xs leading-relaxed text-slate-600 dark:text-slate-300 max-w-md mx-auto">
            {#if brainReady}
              Your digital seed executes bounded reasoning, task orchestration, dynamic Transfiguration UIs, and verified skill evolution.
            {:else}
              All {status.dna_files_verified} `.md` developmental specifications in `specifications/` passed SHA-256 verification. Connect an LLM provider key or run instant Seed diagnostics below.
            {/if}
          </p>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-2 gap-2 text-left">
          {#if !brainReady}
            <button
              type="button"
              on:click={onOpenBrainModal}
              class="rounded-2xl bg-gradient-to-r from-[#b58428] to-[#8f651b] dark:from-[#e3be75] dark:to-[#c29545] p-3 text-xs font-semibold text-white dark:text-[#090a0d] shadow-md hover:brightness-105 transition"
            >
              <div>+ Acquire Brain Key</div>
              <div class="text-[10.5px] opacity-85 font-normal mt-0.5">Gemini · OpenAI · Claude · Ollama</div>
            </button>
          {/if}
          <button
            type="button"
            on:click={() => onRunDiagnostic("nutrients")}
            class="rounded-2xl border dsi-hairline dsi-card-subtle p-3 text-xs hover:border-amber-600/45 transition"
          >
            <div class="font-semibold text-slate-900 dark:text-white">Scan Environment Nutrients</div>
            <div class="text-[10.5px] text-slate-500 dark:text-slate-400 mt-0.5">Inspect workspace & framework posture</div>
          </button>
          <button
            type="button"
            on:click={() => onRunDiagnostic("dna")}
            class="rounded-2xl border dsi-hairline dsi-card-subtle p-3 text-xs hover:border-amber-600/45 transition"
          >
            <div class="font-semibold text-slate-900 dark:text-white">Verify Digital DNA (.md)</div>
            <div class="text-[10.5px] text-slate-500 dark:text-slate-400 mt-0.5">Check SHA-256 seals across 9 blueprints</div>
          </button>
          <button
            type="button"
            on:click={() => onRunDiagnostic("sandbox")}
            class="rounded-2xl border dsi-hairline dsi-card-subtle p-3 text-xs hover:border-amber-600/45 transition"
          >
            <div class="font-semibold text-slate-900 dark:text-white">Probe OS Sandbox Gate</div>
            <div class="text-[10.5px] text-slate-500 dark:text-slate-400 mt-0.5">Run macOS Seatbelt escape verification</div>
          </button>
        </div>
      </div>
    {/if}

    {#each diagnostics as d (d.id)}
      {@const isOpen = expandedDiagnostics[d.id] ?? true}
      <div class="max-w-2xl mx-auto">
        <button
          type="button"
          on:click={() => (expandedDiagnostics = { ...expandedDiagnostics, [d.id]: !isOpen })}
          class="inline-flex items-center gap-2 text-xs font-medium text-slate-500 dark:text-slate-400 hover:text-slate-900 dark:hover:text-white transition"
        >
          <span>{d.title}</span>
          <span class="text-[10px]">{isOpen ? "⌄" : "›"}</span>
        </button>
        {#if isOpen}
          <div class="mt-2 dsi-card-subtle rounded-2xl px-4 py-3 text-[11.5px] font-mono leading-relaxed text-slate-700 dark:text-slate-200 whitespace-pre-wrap">
            {d.body}
          </div>
        {/if}
      </div>
    {/each}

    {#each messages as m (m.message_id)}
      <div class="max-w-2xl mx-auto">
        {#if m.role === "user"}
          <div class="flex justify-end">
            <div class="max-w-[85%] rounded-2xl dsi-card-subtle px-4 py-2.5 text-[13px] leading-relaxed text-slate-900 dark:text-white shadow-sm">
              <p class="whitespace-pre-wrap break-words m-0">{m.content}</p>
            </div>
          </div>
        {:else}
          <article class="space-y-1.5">
            <div class="flex items-center justify-between text-[10.5px] font-mono text-slate-500 dark:text-slate-400">
              <span class="inline-flex items-center gap-1.5 font-semibold text-slate-700 dark:text-slate-300">
                <span class="h-1.5 w-1.5 rounded-full bg-emerald-500"></span>
                Agent-DSI
                {#if parseProvenance(m.provenance_json)}
                  <span class="font-normal opacity-75">· {parseProvenance(m.provenance_json)}</span>
                {/if}
              </span>
              <div class="flex items-center gap-2">
                <button
                  type="button"
                  on:click={() => onSpeakText(m.content)}
                  class="hover:text-slate-900 dark:hover:text-white inline-flex items-center"
                  title="Read aloud"
                  aria-label="Read message aloud"
                >
                  <svg viewBox="0 0 24 24" class="h-3.5 w-3.5" fill="none" stroke="currentColor" stroke-width="1.8">
                    <path d="M11 5 6 9H3v6h3l5 4V5z" stroke-linejoin="round" />
                    <path d="M15.5 8.5a5 5 0 0 1 0 7" stroke-linecap="round" />
                  </svg>
                </button>
                <span>{formatTime(m.created_at_ms)}</span>
              </div>
            </div>
            <div class="dsi-card rounded-2xl px-4 py-3 text-[13.5px] leading-relaxed text-slate-800 dark:text-slate-100">
              <MarkdownPreview content={m.content} />
            </div>
          </article>
        {/if}
      </div>
    {/each}

    {#if pendingApprovals.length > 0}
      <div class="max-w-2xl mx-auto space-y-2">
        {#each pendingApprovals as ap (ap.approval_id)}
          <div class="rounded-2xl border border-amber-500/45 bg-amber-500/10 backdrop-blur-md p-3.5 flex flex-wrap items-center justify-between gap-3 text-xs">
            <div>
              <div class="font-semibold text-amber-900 dark:text-amber-200">
                Approval Required · {ap.action_summary}
              </div>
              <div class="text-[11px] font-mono text-amber-800/80 dark:text-amber-300/80">
                Target: {ap.target} · {ap.reversibility}
              </div>
            </div>
            <div class="flex gap-2">
              <button
                type="button"
                on:click={() => onDecision(ap.approval_id, true)}
                class="rounded-xl bg-emerald-600 px-3 py-1.5 font-semibold text-white"
              >
                Approve
              </button>
              <button
                type="button"
                on:click={() => onDecision(ap.approval_id, false)}
                class="rounded-xl border border-rose-500/40 bg-rose-500/10 px-3 py-1.5 font-semibold text-rose-700 dark:text-rose-300"
              >
                Deny
              </button>
            </div>
          </div>
        {/each}
      </div>
    {/if}

    {#if streaming}
      <div class="max-w-2xl mx-auto dsi-card rounded-2xl px-4 py-3 space-y-1.5">
        <div class="flex items-center gap-2 text-[10.5px] font-mono text-emerald-700 dark:text-emerald-400">
          <span class="h-2 w-2 rounded-full bg-emerald-500 animate-pulse"></span>
          Synthesizing response...
        </div>
        <p class="whitespace-pre-wrap break-words m-0 text-[13.5px] leading-relaxed text-slate-800 dark:text-slate-100">
          {streamingDraft || "Grounded in verified Digital DNA..."}
        </p>
      </div>
    {/if}
  </div>

  <div class="px-4 sm:px-8 pb-4 pt-2 relative">
    {#if showQuickMenu}
      <div class="max-w-2xl mx-auto mb-2 dsi-card rounded-2xl p-2 flex flex-wrap gap-1.5 text-xs">
        <button
          type="button"
          on:click={() => { showQuickMenu = false; onRunDiagnostic("nutrients"); }}
          class="rounded-xl px-2.5 py-1.5 hover:bg-black/5 dark:hover:bg-white/5"
        >
          Scan Nutrients
        </button>
        <button
          type="button"
          on:click={() => { showQuickMenu = false; onRunDiagnostic("dna"); }}
          class="rounded-xl px-2.5 py-1.5 hover:bg-black/5 dark:hover:bg-white/5"
        >
          Verify .md DNA
        </button>
        <button
          type="button"
          on:click={() => { showQuickMenu = false; composerMode = "task"; }}
          class="rounded-xl px-2.5 py-1.5 hover:bg-black/5 dark:hover:bg-white/5"
        >
          Orchestrate Job
        </button>
        <button
          type="button"
          on:click={() => { showQuickMenu = false; composerMode = "transfigure"; }}
          class="rounded-xl px-2.5 py-1.5 hover:bg-black/5 dark:hover:bg-white/5"
        >
          Transfigure UI
        </button>
      </div>
    {/if}

    {#if voiceNotice}
      <div class="max-w-2xl mx-auto mb-1.5 text-[11px] font-mono text-amber-700 dark:text-amber-300 px-2">
        {voiceNotice}
      </div>
    {/if}

    <form
      class="max-w-2xl mx-auto dsi-card rounded-2xl px-3 py-2 space-y-2 shadow-xl"
      on:submit|preventDefault={handleSubmit}
    >
      <div class="flex items-center gap-2">
        <button
          type="button"
          on:click={() => (showQuickMenu = !showQuickMenu)}
          class="h-7 w-7 shrink-0 rounded-xl border dsi-hairline flex items-center justify-center text-sm text-slate-600 dark:text-slate-300 hover:bg-black/5 dark:hover:bg-white/5"
          aria-label="Quick mission actions"
        >
          +
        </button>

        <input
          type="text"
          bind:value={draft}
          disabled={halted}
          placeholder={halted
            ? "Runtime halted (AGT-09) — click Resume to continue..."
            : composerMode === "task"
              ? "Delegate a bounded job to orchestrate..."
              : composerMode === "transfigure"
                ? "Describe workspace intent to transfigure..."
                : brainReady
                  ? "Reply or instruct Agent-DSI..."
                  : "Type a prompt (configure LLM key to unlock reasoning)..."}
          aria-label="Prompt input"
          class="flex-1 bg-transparent py-1 text-sm text-slate-900 dark:text-white placeholder:text-slate-400 focus:outline-none"
        />

        <button
          type="button"
          on:click={toggleVoiceDictation}
          aria-label="Voice dictation"
          class={`h-8 w-8 shrink-0 rounded-xl flex items-center justify-center transition ${
            listening
              ? "bg-rose-500 text-white animate-pulse"
              : "border dsi-hairline text-slate-600 dark:text-slate-200 hover:bg-black/5 dark:hover:bg-white/10"
          }`}
          title="Voice dictation"
        >
          <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.8">
            <rect x="9" y="3" width="6" height="11" rx="3" />
            <path d="M5 10a7 7 0 0 0 14 0" stroke-linecap="round" />
            <path d="M12 17v4M8 21h8" stroke-linecap="round" />
          </svg>
        </button>

        {#if streaming}
          <button
            type="button"
            on:click={onStopStream}
            class="rounded-xl border border-rose-500/40 bg-rose-500/15 px-3 py-1.5 text-xs font-semibold text-rose-700 dark:text-rose-300"
          >
            Stop
          </button>
        {:else if draft.trim()}
          <button
            type="submit"
            disabled={halted}
            class="rounded-xl bg-gradient-to-r from-[#b58428] to-[#8f651b] dark:from-[#e3be75] dark:to-[#c29545] px-3 py-1.5 text-xs font-semibold text-white dark:text-[#090a0d]"
          >
            ↑
          </button>
        {/if}
      </div>

      <div class="flex flex-wrap items-center justify-between gap-2 pt-1 border-t dsi-hairline text-[11px]">
        <div class="flex items-center gap-1">
          {#each ["chat", "task", "transfigure"] as m}
            <button
              type="button"
              on:click={() => (composerMode = m as "chat" | "task" | "transfigure")}
              class={`rounded-lg px-2 py-0.5 font-medium capitalize transition ${
                composerMode === m
                  ? "bg-amber-500/15 text-amber-800 dark:text-[#e0b86b] font-semibold"
                  : "text-slate-500 dark:text-slate-400 hover:text-slate-900 dark:hover:text-white"
              }`}
            >
              {m}
            </button>
          {/each}
        </div>

        <button
          type="button"
          on:click={onOpenBrainModal}
          class="font-mono text-[11px] text-slate-600 dark:text-slate-300 hover:text-amber-700 dark:hover:text-[#e0b86b] transition"
        >
          {brain ? `${brain.model} · Auto ⌄` : "Configure LLM Brain ⌄"}
        </button>
      </div>
    </form>
  </div>
</div>
