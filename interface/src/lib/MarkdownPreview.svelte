<script lang="ts">
  export let content = "";

  type InlineToken = {
    kind: "text" | "bold" | "italic" | "code";
    value: string;
  };

  type MdBlock =
    | { kind: "heading"; level: number; text: string }
    | { kind: "code"; lang: string; text: string }
    | { kind: "blockquote"; lines: string[] }
    | { kind: "ul"; items: string[] }
    | { kind: "ol"; items: string[] }
    | { kind: "table"; headers: string[]; rows: string[][] }
    | { kind: "hr" }
    | { kind: "paragraph"; text: string };

  function parseInline(input: string): InlineToken[] {
    const out: InlineToken[] = [];
    const regex = /(`[^`]+`|\*\*[^*]+\*\*|\*[^*]+\*)/g;
    let lastIndex = 0;
    for (const match of input.matchAll(regex)) {
      const idx = match.index ?? 0;
      if (idx > lastIndex) {
        out.push({ kind: "text", value: input.slice(lastIndex, idx) });
      }
      const token = match[0];
      if (token.startsWith("`") && token.endsWith("`")) {
        out.push({ kind: "code", value: token.slice(1, -1) });
      } else if (token.startsWith("**") && token.endsWith("**")) {
        out.push({ kind: "bold", value: token.slice(2, -2) });
      } else if (token.startsWith("*") && token.endsWith("*")) {
        out.push({ kind: "italic", value: token.slice(1, -1) });
      } else {
        out.push({ kind: "text", value: token });
      }
      lastIndex = idx + token.length;
    }
    if (lastIndex < input.length) {
      out.push({ kind: "text", value: input.slice(lastIndex) });
    }
    return out;
  }

  function splitTableRow(line: string): string[] {
    return line
      .trim()
      .replace(/^\|/, "")
      .replace(/\|$/, "")
      .split("|")
      .map((cell) => cell.trim());
  }

  function isTableDivider(line: string): boolean {
    const trimmed = line.trim();
    return /^\|?(\s*:?-+:?\s*\|)+\s*:?-+:?\s*\|?$/.test(trimmed);
  }

  function parseBlocks(src: string): MdBlock[] {
    const lines = src.replace(/\r\n/g, "\n").split("\n");
    const blocks: MdBlock[] = [];
    let i = 0;

    while (i < lines.length) {
      const line = lines[i];
      const trimmed = line.trim();

      if (!trimmed) {
        i += 1;
        continue;
      }

      if (trimmed.startsWith("```")) {
        const lang = trimmed.slice(3).trim();
        const buf: string[] = [];
        i += 1;
        while (i < lines.length && !lines[i].trim().startsWith("```")) {
          buf.push(lines[i]);
          i += 1;
        }
        i += 1;
        blocks.push({ kind: "code", lang, text: buf.join("\n") });
        continue;
      }

      if (/^(-{3,}|\*{3,})$/.test(trimmed)) {
        blocks.push({ kind: "hr" });
        i += 1;
        continue;
      }

      const headingMatch = trimmed.match(/^(#{1,4})\s+(.+)$/);
      if (headingMatch) {
        blocks.push({
          kind: "heading",
          level: headingMatch[1].length,
          text: headingMatch[2],
        });
        i += 1;
        continue;
      }

      if (
        trimmed.includes("|") &&
        i + 1 < lines.length &&
        isTableDivider(lines[i + 1])
      ) {
        const headers = splitTableRow(trimmed);
        i += 2;
        const rows: string[][] = [];
        while (i < lines.length && lines[i].trim().includes("|") && lines[i].trim() !== "") {
          rows.push(splitTableRow(lines[i]));
          i += 1;
        }
        blocks.push({ kind: "table", headers, rows });
        continue;
      }

      if (trimmed.startsWith(">")) {
        const qLines: string[] = [];
        while (i < lines.length && lines[i].trim().startsWith(">")) {
          qLines.push(lines[i].trim().replace(/^>\s?/, ""));
          i += 1;
        }
        blocks.push({ kind: "blockquote", lines: qLines });
        continue;
      }

      if (/^[-*+]\s+/.test(trimmed)) {
        const items: string[] = [];
        while (i < lines.length && /^[-*+]\s+/.test(lines[i].trim())) {
          items.push(lines[i].trim().replace(/^[-*+]\s+/, ""));
          i += 1;
        }
        blocks.push({ kind: "ul", items });
        continue;
      }

      if (/^\d+\.\s+/.test(trimmed)) {
        const items: string[] = [];
        while (i < lines.length && /^\d+\.\s+/.test(lines[i].trim())) {
          items.push(lines[i].trim().replace(/^\d+\.\s+/, ""));
          i += 1;
        }
        blocks.push({ kind: "ol", items });
        continue;
      }

      const para: string[] = [];
      while (
        i < lines.length &&
        lines[i].trim() !== "" &&
        !lines[i].trim().startsWith("```") &&
        !/^(#{1,4})\s+/.test(lines[i].trim()) &&
        !/^[-*+]\s+/.test(lines[i].trim()) &&
        !/^\d+\.\s+/.test(lines[i].trim()) &&
        !lines[i].trim().startsWith(">")
      ) {
        para.push(lines[i].trim());
        i += 1;
      }
      blocks.push({ kind: "paragraph", text: para.join(" ") });
    }

    return blocks;
  }

  $: blocks = parseBlocks(content);
</script>

<div class="space-y-3 text-xs sm:text-[13px] leading-relaxed text-slate-800 dark:text-slate-200 min-w-0 max-w-full [overflow-wrap:anywhere]">
  {#each blocks as block}
    {#if block.kind === "heading"}
      {#if block.level === 1}
        <h1 class="text-base sm:text-lg font-semibold tracking-tight text-slate-900 dark:text-white pt-1 border-b dsi-hairline pb-1.5">
          {block.text}
        </h1>
      {:else if block.level === 2}
        <h2 class="text-sm font-semibold text-amber-800 dark:text-[#e0b86b] pt-2">
          {block.text}
        </h2>
      {:else}
        <h3 class="text-xs sm:text-[13px] font-semibold text-slate-900 dark:text-slate-100 pt-1">
          {block.text}
        </h3>
      {/if}
    {:else if block.kind === "code"}
      <div class="rounded-xl border dsi-hairline bg-slate-950/90 text-slate-100 overflow-x-auto">
        {#if block.lang}
          <div class="px-3 py-1 border-b border-white/10 text-[10px] font-mono uppercase tracking-wider text-slate-400">
            {block.lang}
          </div>
        {/if}
        <pre class="p-3 text-[11.5px] font-mono leading-relaxed m-0 whitespace-pre">{block.text}</pre>
      </div>
    {:else if block.kind === "blockquote"}
      <blockquote class="border-l-2 border-amber-600/60 dark:border-[#e0b86b]/60 pl-3.5 py-0.5 text-slate-600 dark:text-slate-300 italic space-y-1">
        {#each block.lines as ql}
          <p class="m-0">{ql}</p>
        {/each}
      </blockquote>
    {:else if block.kind === "ul"}
      <ul class="list-disc pl-5 space-y-1 m-0">
        {#each block.items as item}
          <li>
            {#each parseInline(item) as tok}
              {#if tok.kind === "bold"}
                <strong class="font-semibold text-slate-900 dark:text-white">{tok.value}</strong>
              {:else if tok.kind === "italic"}
                <em>{tok.value}</em>
              {:else if tok.kind === "code"}
                <code class="rounded px-1.5 py-0.5 text-[11px] font-mono dsi-card-subtle text-amber-800 dark:text-[#e0b86b]">{tok.value}</code>
              {:else}
                {tok.value}
              {/if}
            {/each}
          </li>
        {/each}
      </ul>
    {:else if block.kind === "ol"}
      <ol class="list-decimal pl-5 space-y-1 m-0">
        {#each block.items as item}
          <li>
            {#each parseInline(item) as tok}
              {#if tok.kind === "bold"}
                <strong class="font-semibold text-slate-900 dark:text-white">{tok.value}</strong>
              {:else if tok.kind === "italic"}
                <em>{tok.value}</em>
              {:else if tok.kind === "code"}
                <code class="rounded px-1.5 py-0.5 text-[11px] font-mono dsi-card-subtle text-amber-800 dark:text-[#e0b86b]">{tok.value}</code>
              {:else}
                {tok.value}
              {/if}
            {/each}
          </li>
        {/each}
      </ol>
    {:else if block.kind === "table"}
      <div class="overflow-x-auto rounded-xl border dsi-hairline">
        <table class="w-full text-left border-collapse text-xs">
          <thead class="dsi-card-subtle text-[10.5px] uppercase tracking-wider text-slate-500 dark:text-slate-400">
            <tr>
              {#each block.headers as head}
                <th class="px-3 py-2 font-semibold border-b dsi-hairline">{head}</th>
              {/each}
            </tr>
          </thead>
          <tbody class="divide-y dsi-hairline">
            {#each block.rows as row}
              <tr>
                {#each row as cell}
                  <td class="px-3 py-2 align-top">
                    {#each parseInline(cell) as tok}
                      {#if tok.kind === "bold"}
                        <strong class="font-semibold text-slate-900 dark:text-white">{tok.value}</strong>
                      {:else if tok.kind === "code"}
                        <code class="rounded px-1 py-0.5 text-[11px] font-mono dsi-card-subtle">{tok.value}</code>
                      {:else}
                        {tok.value}
                      {/if}
                    {/each}
                  </td>
                {/each}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {:else if block.kind === "hr"}
      <hr class="border-t dsi-hairline my-2" />
    {:else}
      <p class="m-0">
        {#each parseInline(block.text) as tok}
          {#if tok.kind === "bold"}
            <strong class="font-semibold text-slate-900 dark:text-white">{tok.value}</strong>
          {:else if tok.kind === "italic"}
            <em>{tok.value}</em>
          {:else if tok.kind === "code"}
            <code class="rounded px-1.5 py-0.5 text-[11px] font-mono dsi-card-subtle text-amber-800 dark:text-[#e0b86b]">{tok.value}</code>
          {:else}
            {tok.value}
          {/if}
        {/each}
      </p>
    {/if}
  {/each}
</div>
