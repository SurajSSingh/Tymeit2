<script lang="ts">
  import { ChevronRight } from "@lucide/svelte";

  import type { Entry } from "../platform/backend.ts";
  import { time } from "./journal.svelte.ts";
  let { entry, compact, edit }: { entry: Entry; compact: boolean; edit: (entry: Entry) => void } =
    $props();
</script>

<button
  class={[
    "panel flex w-full gap-3 p-4 text-left hover:border-primary",
    compact ? "items-center" : "flex-col",
  ]}
  aria-label={time(entry.at) + " " + entry.text}
  onclick={() => edit(entry)}
>
  <span
    class="flex shrink-0 items-center justify-between gap-2 text-sm font-semibold text-muted tabular-nums"
  >
    {time(entry.at)}
    {#if !compact}<ChevronRight size={16} />{/if}
  </span>
  <span class="min-w-0 flex-1 leading-loose whitespace-pre-wrap wrap-anywhere">
    {#each entry.text.split(/([#@+][^\s]+)/u) as word}<span
        class={/^[#@+]/u.test(word)
          ? "rounded-lg bg-canvas px-1.5 py-1 font-semibold text-primary"
          : ""}
      >
        {word}
      </span>{/each}
  </span>
  {#if compact}<ChevronRight size={16} class="text-muted" />{/if}
</button>
