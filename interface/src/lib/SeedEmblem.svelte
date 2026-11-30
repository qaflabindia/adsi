<script lang="ts">
  export let state: "dormant" | "ready" | "halted" | "streaming" = "dormant";
  export let size = 34;

  $: ringClass =
    state === "halted"
      ? "stroke-rose-500"
      : state === "ready" || state === "streaming"
        ? "stroke-emerald-500 dark:stroke-emerald-400"
        : "stroke-amber-600 dark:stroke-[#dab166]";

  $: coreClass =
    state === "halted"
      ? "fill-rose-500"
      : state === "ready" || state === "streaming"
        ? "fill-emerald-500 dark:fill-emerald-400"
        : "fill-amber-600 dark:fill-[#dab166]";
</script>

<div
  class="relative inline-flex shrink-0 items-center justify-center"
  style="width:{size}px;height:{size}px"
  aria-hidden="true"
>
  <svg viewBox="0 0 40 40" class="h-full w-full overflow-visible">
    <circle
      cx="20"
      cy="20"
      r="16"
      fill="none"
      stroke-width="1.25"
      stroke-dasharray="3 4"
      class={`${ringClass} opacity-60 ${state === "streaming" ? "dsi-seed-pulse" : ""}`}
    />
    <circle
      cx="20"
      cy="20"
      r="11"
      fill="none"
      stroke-width="1.5"
      class={`${ringClass} opacity-90`}
    />
    <path
      d="M20 11 L26 20 L20 29 L14 20 Z"
      fill="none"
      stroke-width="1.2"
      class={`${ringClass} opacity-55`}
    />
    <circle cx="20" cy="20" r="3.6" class={coreClass} />
  </svg>
</div>
