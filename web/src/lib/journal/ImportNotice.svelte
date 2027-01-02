<script lang="ts">
  import type { Journal } from "./journal.svelte.ts";
  let { journal, hidden, show }: { journal: Journal; hidden: boolean; show: () => void } = $props();
</script>

{#if journal.job && !hidden}
  <button
    class="flex w-full items-center justify-between gap-2 bg-soft px-4 py-3 text-left text-sm font-semibold text-primary"
    disabled={journal.busy}
    onclick={show}
  >
    <span>{journal.job.label}</span><span>View import</span>
  </button>
{/if}
