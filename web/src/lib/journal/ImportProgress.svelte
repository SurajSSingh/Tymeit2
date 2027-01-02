<script lang="ts">
  import { onMount } from "svelte";

  import type { ImportJob } from "./import-job.svelte.ts";
  import { duration, type Journal } from "./journal.svelte.ts";
  let {
    job,
    journal,
    hide,
    close,
  }: { job: ImportJob; journal: Journal; hide: () => void; close: () => void } = $props();
  let now = $state(Date.now());
  onMount(() => {
    const timer = setInterval(() => (now = Date.now()), 1000);
    return () => clearInterval(timer);
  });
  const counts = $derived(
    job.state.kind === "preparing" && job.state.total > 0
      ? { value: job.state.done, max: job.state.total }
      : {},
  );
  const preparing = $derived(job.state.kind === "preparing");
</script>

<section class="grid gap-3 rounded-xl bg-soft p-4">
  <div class="flex justify-between gap-2 text-xs text-muted">
    <span>{(job.file.size / 1048576).toFixed(1)} MB</span>
    <span class="tabular-nums">{duration((now - job.started) / 1000)} elapsed</span>
  </div>
  <p class="font-bold" role="status">{journal.busy ? "Saving your journal…" : job.label}</p>
  {#if preparing || journal.busy}
    <progress {...counts} aria-label="Import progress" class="h-2 w-full accent-primary"></progress>
  {/if}
</section>
{#if !journal.busy}
  {#if preparing}
    <p>
      Keep the app open. You can keep working while the preview builds. Nothing is saved until you
      confirm.
    </p>
    <button class="btn primary" onclick={hide}>Run in background</button>
  {:else}
    <button class="btn primary" onclick={() => void journal.prepare(job.file)}>
      Refresh preview
    </button>
  {/if}
  <button class="btn" onclick={close}>Cancel import</button>
{/if}
