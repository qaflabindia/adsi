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

<section class="declarative-view" aria-label={spec.title}>
  <header class="view-header">
    <h2>{spec.title}</h2>
    <span class="badge">{spec.kind}</span>
  </header>

  <div class="components">
    {#each spec.components as comp (comp.id)}
      {#if !ALLOWED_TYPES.has(comp.type)}
        <div class="rejected" role="alert">
          Blocked unsupported component type: {comp.type}
        </div>
      {:else if comp.type === "text"}
        <p class="comp-text">{String(comp.data ?? comp.label ?? "")}</p>
      {:else if comp.type === "status"}
        <div class="comp-status">
          <strong>{comp.label ?? comp.id}:</strong>
          <span>{JSON.stringify(comp.data)}</span>
        </div>
      {:else if comp.type === "key_value" && comp.data && typeof comp.data === "object"}
        <dl class="comp-kv">
          {#each Object.entries(comp.data as Record<string, unknown>) as [k, v]}
            <dt>{k}</dt>
            <dd>{String(v)}</dd>
          {/each}
        </dl>
      {:else if comp.type === "form_input"}
        <label class="comp-field">
          <span>{comp.label ?? comp.id}</span>
          {#if comp.input_type === "select" && comp.options}
            <select
              required={comp.required ?? false}
              on:change={(e) => handleInput(comp.id, e.currentTarget.value)}
            >
              {#each comp.options as opt}
                <option value={opt}>{opt}</option>
              {/each}
            </select>
          {:else if comp.input_type === "checkbox"}
            <input
              type="checkbox"
              on:change={(e) => handleInput(comp.id, String(e.currentTarget.checked))}
            />
          {:else}
            <input
              type={comp.input_type === "number" ? "number" : comp.input_type === "date" ? "date" : "text"}
              required={comp.required ?? false}
              on:input={(e) => handleInput(comp.id, e.currentTarget.value)}
            />
          {/if}
        </label>
      {:else if comp.type === "table" && comp.data && typeof comp.data === "object"}
        {@const table = comp.data as { columns?: string[]; rows?: unknown[][] }}
        <div class="table-wrap">
          <table>
            <thead>
              <tr>
                {#each table.columns ?? [] as col}
                  <th>{col}</th>
                {/each}
              </tr>
            </thead>
            <tbody>
              {#each table.rows ?? [] as row}
                <tr>
                  {#each row as cell}
                    <td>{String(cell)}</td>
                  {/each}
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {:else if comp.type === "chart" && comp.data && typeof comp.data === "object"}
        {@const chart = comp.data as { labels?: string[]; values?: number[] }}
        {@const maxVal = Math.max(1, ...(chart.values ?? [1]))}
        <div class="chart-wrap" aria-label={comp.label ?? "Chart"}>
          {#if comp.label}
            <div class="chart-title">{comp.label}</div>
          {/if}
          {#each chart.labels ?? [] as lbl, idx}
            {@const v = Number((chart.values ?? [])[idx] ?? 0)}
            <div class="bar-row">
              <span class="bar-label">{lbl}</span>
              <div class="bar-track">
                <div class="bar-fill" style="width: {(v / maxVal) * 100}%"></div>
              </div>
              <span class="bar-val">{v}</span>
            </div>
          {/each}
        </div>
      {:else}
        <pre class="comp-preview">{typeof comp.data === "string" ? comp.data : JSON.stringify(comp.data, null, 2)}</pre>
      {/if}
    {/each}
  </div>

  {#if spec.actions.length > 0}
    <footer class="actions">
      {#each spec.actions as action (action.id)}
        <button type="button" on:click={() => onAction(action.id, formValues)}>
          {action.label}
        </button>
      {/each}
    </footer>
  {/if}
</section>

<style>
  .declarative-view {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    padding: 0.75rem;
    border: 1px solid #334155;
    border-radius: 8px;
    background: #0f172a;
  }
  .view-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .view-header h2 {
    margin: 0;
    font-size: 0.95rem;
  }
  .badge {
    font-size: 0.75rem;
    padding: 0.15rem 0.5rem;
    border-radius: 999px;
    background: #1e293b;
    color: #93c5fd;
  }
  .comp-field {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
    font-size: 0.85rem;
  }
  .comp-kv {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0.25rem 0.75rem;
    font-size: 0.8rem;
    margin: 0;
  }
  .comp-kv dt {
    color: #94a3b8;
  }
  .comp-kv dd {
    margin: 0;
  }
  .table-wrap {
    overflow-x: auto;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.8rem;
  }
  th,
  td {
    border: 1px solid #334155;
    padding: 0.3rem 0.5rem;
    text-align: left;
  }
  .chart-wrap {
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
    font-size: 0.78rem;
  }
  .chart-title {
    color: #94a3b8;
  }
  .bar-row {
    display: grid;
    grid-template-columns: 110px 1fr 40px;
    align-items: center;
    gap: 0.5rem;
  }
  .bar-track {
    height: 8px;
    background: #1e293b;
    border-radius: 4px;
    overflow: hidden;
  }
  .bar-fill {
    height: 100%;
    background: #38bdf8;
  }
  .actions {
    display: flex;
    gap: 0.5rem;
    justify-content: flex-end;
  }
  .rejected {
    color: #fca5a5;
    font-size: 0.85rem;
  }
</style>
