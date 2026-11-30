<script lang="ts">
  import type { ArtifactRow } from "./daemonClient";

  export let artifacts: ArtifactRow[] = [];
  export let selectedContent = "";
  export let onInspect: (artifactId: string) => void;
</script>

<section class="artefact-panel" aria-label="Verified Artefacts">
  {#if artifacts.length === 0}
    <p class="empty">No verified artefacts produced yet.</p>
  {:else}
    {#each artifacts as art (art.artifact_id)}
      <article class="art-card">
        <header>
          <strong>{art.path.split("/").pop()}</strong>
          <span class="mime">{art.media_type}</span>
        </header>
        <div class="meta">SHA-256: {art.sha256.slice(0, 16)}…</div>
        <footer class="actions">
          <button type="button" on:click={() => onInspect(art.artifact_id)}>Inspect</button>
        </footer>
      </article>
    {/each}
  {/if}

  {#if selectedContent}
    <pre class="preview">{selectedContent}</pre>
  {/if}
</section>

<style>
  .artefact-panel {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }
  .art-card {
    padding: 0.55rem;
    border: 1px solid #1e293b;
    border-radius: 6px;
    background: #0f172a;
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
  }
  .art-card header {
    display: flex;
    justify-content: space-between;
    font-size: 0.85rem;
  }
  .mime,
  .meta {
    font-size: 0.74rem;
    color: #94a3b8;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
  }
  .preview {
    padding: 0.55rem;
    border: 1px solid #334155;
    border-radius: 6px;
    background: #020617;
    font-size: 0.78rem;
    max-height: 220px;
    overflow: auto;
    white-space: pre-wrap;
  }
  .empty {
    font-size: 0.8rem;
    color: #94a3b8;
  }
</style>
