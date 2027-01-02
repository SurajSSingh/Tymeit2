<script lang="ts">
  import { onMount } from "svelte";

  import { Updates } from "../platform/platform.ts";
  import { getRuntime } from "../runtime.ts";

  let { busy, draft, more }: { busy: boolean; draft: boolean; more: boolean } = $props();
  const runtime = getRuntime();
  let apply = $state.raw<() => void>();
  let later = $state(false);

  onMount(() => {
    const controller = new AbortController();
    void runtime.runPromise(Updates).then((updates) => {
      return updates.watch((reload) => {
        apply = reload;
      }, controller.signal);
    });
    return () => controller.abort();
  });
</script>

{#if apply && (!later || more)}
  <aside
    class="flex flex-wrap items-center justify-between gap-2 bg-soft px-4 py-2 text-sm"
    aria-label="App update"
  >
    <p role="status" class="font-semibold">
      Update ready{draft ? " · Finish your quick note before reloading." : ""}
    </p>
    <div class="flex gap-2">
      {#if !more}
        <button class="btn text-muted" onclick={() => (later = true)}>Later</button>
      {/if}
      <button class="btn primary disabled:opacity-50" disabled={busy || draft} onclick={apply}>
        Update and reload
      </button>
    </div>
  </aside>
{/if}
