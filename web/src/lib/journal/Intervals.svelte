<script lang="ts">
  import type { Entry } from "../platform/backend.ts";
  import { duration, time, type Journal } from "./journal.svelte.ts";
  let { journal, entry }: { journal: Journal; entry: Entry | undefined } = $props();
  // Both lists are newest first. Stop as soon as the interval has passed.
  function within<T>(items: T[], stamp: (item: T) => number, start: number, end: number) {
    const matches: T[] = [];
    for (const item of items) {
      const at = stamp(item);
      if (at < start) break;
      if (at <= end) matches.push(item);
    }
    return matches;
  }
  const spans = $derived(
    entry
      ? within(journal.view?.spans ?? [], (s) => s.end, entry.at, entry.at).filter(
          (s) => s.id === entry?.id,
        )
      : [],
  );
</script>

{#each spans as span}
  <section class="mb-4 grid gap-2 rounded-xl bg-soft p-4 text-sm">
    <h3 class="font-bold">#{span.tag} · {duration((span.end - span.start) / 1000)}</h3>
    <p>{new Date(span.start).toLocaleString()} – {new Date(span.end).toLocaleString()}</p>
    {#each within(journal.view?.entries ?? [], (e) => e.at, span.start, span.end).filter((e) => e.id !== span.id) as note (note.id)}
      <p class="wrap-anywhere"><strong>{time(note.at)}</strong> {note.text}</p>
    {:else}
      <p class="text-muted">No other entries during this timer.</p>
    {/each}
  </section>
{/each}
