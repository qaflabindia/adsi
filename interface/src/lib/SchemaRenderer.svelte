<script lang="ts">
  import type { ViewSpec } from "../types";

  export let spec: ViewSpec;
  export let onAction: (actionId: string, values: Record<string, string>) => void = () => {};

  const ALLOWED_TYPES = new Set([
    "text",
    "status",
    "key_value",
    "form_input",
    "table",
    "chart",
    "file_preview",
  ]);

  let formValues: Record<string, string> = {};

  function handleInput(id: string, value: string): void {
    formValues = { ...formValues, [id]: value };
  }
</script>

<section class="dsi-card rounded-2xl p-5 space-y-4" aria-label={spec.title}>
  <header class="flex items-center justify-between gap-3 pb-3 border-b dsi-hairline">
    <div>
      <div class="text-[10px] font-mono uppercase tracking-[0.14em] text-amber-700 dark:text-[#dab166]">
        Declarative Transfiguration · {spec.view_id}
      </div>
      <h3 class="text-base font-semibold text-slate-900 dark:text-[#f1efe9] mt-0.5">{spec.title}</h3>
    </div>
    <span class="rounded-full border dsi-hairline dsi-card-subtle px-2.5 py-0.5 text-[10.5px] font-mono text-slate-600 dark:text-slate-300">
      {spec.kind}
    </span>
  </header>

  <div class="space-y-3.5">
    {#each spec.components as comp (comp.id)}
      {#if !ALLOWED_TYPES.has(comp.type)}
        <div class="rounded-xl border border-rose-500/40 bg-rose-500/10 p-3 text-xs text-rose-700 dark:text-rose-300" role="alert">
          Blocked unsupported declarative primitive: {comp.type}
        </div>
      {:else if comp.type === "text"}
        <p class="text-xs leading-relaxed text-slate-600 dark:text-slate-300 m-0">
          {String(comp.data ?? comp.label ?? "")}
        </p>
      {:else if comp.type === "status"}
        <div class="rounded-xl dsi-card-subtle px-3.5 py-2.5 flex items-center justify-between text-xs">
          <span class="font-medium text-slate-700 dark:text-slate-300">{comp.label ?? comp.id}</span>
          <span class="font-mono text-[11px] text-amber-700 dark:text-[#dab166]">{JSON.stringify(comp.data)}</span>
        </div>
      {:else if comp.type === "key_value" && comp.data && typeof comp.data === "object"}
        <dl class="grid grid-cols-1 sm:grid-cols-2 gap-2.5 m-0">
          {#each Object.entries(comp.data as Record<string, unknown>) as [k, v]}
            <div class="rounded-xl dsi-card-subtle px-3.5 py-2.5">
              <dt class="text-[10px] font-mono uppercase tracking-wider text-slate-500 dark:text-slate-400">{k}</dt>
              <dd class="m-0 mt-0.5 text-xs font-medium text-slate-900 dark:text-slate-100">{String(v)}</dd>
            </div>
          {/each}
        </dl>
      {:else if comp.type === "form_input"}
        <label class="block space-y-1.5">
          <span class="text-[11px] font-medium text-slate-600 dark:text-slate-300">
            {comp.label ?? comp.id}{comp.required ? " *" : ""}
          </span>
          {#if comp.input_type === "select" && comp.options}
            <select
              required={comp.required ?? false}
              on:change={(e) => handleInput(comp.id, e.currentTarget.value)}
              class="w-full rounded-xl border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-3 py-2 text-xs text-slate-900 dark:text-slate-100"
            >
              {#each comp.options as opt}
                <option value={opt}>{opt}</option>
              {/each}
            </select>
          {:else if comp.input_type === "checkbox"}
            <input
              type="checkbox"
              on:change={(e) => handleInput(comp.id, String(e.currentTarget.checked))}
              class="rounded accent-amber-600"
            />
          {:else}
            <input
              type={comp.input_type === "number" ? "number" : comp.input_type === "date" ? "date" : "text"}
              required={comp.required ?? false}
              on:input={(e) => handleInput(comp.id, e.currentTarget.value)}
              class="w-full rounded-xl border dsi-hairline bg-slate-50 dark:bg-[#090b10] px-3 py-2 text-xs text-slate-900 dark:text-slate-100"
            />
          {/if}
        </label>
      {:else if comp.type === "table" && comp.data && typeof comp.data === "object"}
        {@const table = comp.data as { columns?: string[]; rows?: unknown[][] }}
        <div class="overflow-x-auto rounded-xl border dsi-hairline">
          <table class="w-full text-left border-collapse text-xs">
            <thead class="dsi-card-subtle text-[10.5px] uppercase tracking-wider text-slate-500 dark:text-slate-400">
              <tr>
                {#each table.columns ?? [] as col}
                  <th class="px-3.5 py-2.5 font-semibold border-b dsi-hairline">{col}</th>
                {/each}
              </tr>
            </thead>
            <tbody class="divide-y dsi-hairline">
              {#each table.rows ?? [] as row}
                <tr class="hover:bg-black/[0.02] dark:hover:bg-white/[0.02]">
                  {#each row as cell}
                    <td class="px-3.5 py-2 font-mono text-[11.5px] text-slate-800 dark:text-slate-200">{String(cell)}</td>
                  {/each}
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {:else if comp.type === "chart" && comp.data && typeof comp.data === "object"}
        {@const chart = comp.data as { labels?: string[]; values?: number[] }}
        {@const maxVal = Math.max(1, ...(chart.values ?? [1]))}
        <div class="rounded-xl dsi-card-subtle p-4 space-y-2.5" aria-label={comp.label ?? "Chart"}>
          {#if comp.label}
            <div class="text-[11px] font-semibold uppercase tracking-wider text-slate-500 dark:text-slate-400">
              {comp.label}
            </div>
          {/if}
          {#each chart.labels ?? [] as lbl, idx}
            {@const v = Number((chart.values ?? [])[idx] ?? 0)}
            <div class="grid grid-cols-[120px_1fr_44px] items-center gap-3 text-xs">
              <span class="text-slate-600 dark:text-slate-300 truncate">{lbl}</span>
              <div class="h-2.5 rounded-full bg-black/10 dark:bg-white/10 overflow-hidden">
                <div
                  class="h-full rounded-full bg-gradient-to-r from-[#b58428] to-sky-500 dark:from-[#dab166] dark:to-sky-400"
                  style="width: {(v / maxVal) * 100}%"
                ></div>
              </div>
              <span class="text-right font-mono text-[11px] dsi-tabular text-slate-700 dark:text-slate-200">{v}</span>
            </div>
          {/each}
        </div>
      {:else}
        <pre class="rounded-xl border dsi-hairline bg-slate-950 text-slate-100 p-3 text-[11px] font-mono overflow-auto whitespace-pre-wrap">{typeof comp.data === "string" ? comp.data : JSON.stringify(comp.data, null, 2)}</pre>
      {/if}
    {/each}
  </div>

  {#if spec.actions.length > 0}
    <footer class="flex flex-wrap justify-end gap-2 pt-3 border-t dsi-hairline">
      {#each spec.actions as action (action.id)}
        <button
          type="button"
          on:click={() => onAction(action.id, formValues)}
          class="rounded-xl border dsi-hairline px-3.5 py-2 text-xs font-semibold text-slate-800 dark:text-slate-100 hover:border-amber-600/50 dark:hover:border-[#dab166]/50 hover:bg-black/[0.03] dark:hover:bg-white/[0.03] transition"
        >
          {action.label}
        </button>
      {/each}
    </footer>
  {/if}
</section>
