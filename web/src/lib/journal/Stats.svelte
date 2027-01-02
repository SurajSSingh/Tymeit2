<script lang="ts">
  import type { Journal } from "./journal.svelte.ts";
  import { duration } from "./journal.svelte.ts";
  function compactTime(value: number) {
    if (value < 60) return Math.floor(value) + "s";
    if (value < 3600) return Math.floor(value / 60) + "m";
    return Number((value / 3600).toFixed(1)) + "h";
  }
  let { journal }: { journal: Journal } = $props();
</script>

<h2 class="mb-4 text-xl font-bold">Last 7 days</h2>
<div class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
  {#each journal.view?.series ?? [] as s (s.tracker.tag)}
    {const max = $derived(Math.max(1, ...s.days.map(Math.abs)))}
    <section class="panel p-5">
      <h3 class="font-bold">{s.tracker.emoji} {s.tracker.label}</h3>
      <p class="text-sm text-muted">
        Daily {s.tracker.mean ? "average" : "total"}
        {s.tracker.kind === "Timer" ? "· duration" : s.tracker.unit}
      </p>
      <div class="mt-5 flex justify-between gap-1 text-center text-xs">
        {#each s.days as value, i}
          {const label = $derived(
            s.tracker.kind === "Timer" ? compactTime(value) : String(Number(value.toFixed(2))),
          )}
          <div class="min-w-0 flex-1" title={s.tracker.kind === "Timer" ? duration(value) : label}>
            <span class="block truncate">{s.counts[i] ? label : "–"}</span>
            <div class="mx-auto my-2 flex h-16 w-4 items-end rounded bg-canvas">
              <span
                class="block w-full rounded bg-primary"
                style:height={(Math.abs(value) / max) * 100 + "%"}
              ></span>
            </div>
            {new Date(journal.days[i] ?? 0).toLocaleDateString([], { weekday: "short" })}
          </div>
        {/each}
      </div>
    </section>
  {/each}
</div>
