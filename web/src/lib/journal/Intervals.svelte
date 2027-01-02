<script lang="ts">
  import type { Entry } from "../platform/backend.ts";
  import { duration, time, type Journal } from "./journal.svelte.ts";
  let { journal, entry }: { journal: Journal; entry: Entry | undefined } = $props();
  const spans = $derived(journal.view?.spans.filter((s) => s.id === entry?.id) ?? []);
</script>

{#each spans as span}
  <section class="mb-4 grid gap-2 rounded-xl bg-soft p-4 text-sm">
    <h3 class="font-bold">#{span.tag} · {duration((span.end - span.start) / 1000)}</h3>
    <p>{new Date(span.start).toLocaleString()} – {new Date(span.end).toLocaleString()}</p>
    {#each journal.view?.entries.filter((e) => e.id !== span.id && e.at >= span.start && e.at <= span.end) ?? [] as note (note.id)}
      <p class="wrap-anywhere"><strong>{time(note.at)}</strong> {note.text}</p>
    {:else}
      <p class="text-muted">No other entries during this timer.</p>
    {/each}
  </section>
{/each}
