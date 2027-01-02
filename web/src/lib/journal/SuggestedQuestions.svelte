<script lang="ts">
  import type { QuestionLink } from "../platform/backend.ts";
  import type { Journal } from "./journal.svelte.ts";

  let {
    preview,
    selected = $bindable(),
  }: {
    preview: NonNullable<Journal["preview"]>;
    selected: QuestionLink[];
  } = $props();

  const suggestions = $derived(preview.report.suggestions);
  const groups = $derived(Map.groupBy(suggestions, (item) => item.link.timer));
  const fields = $derived(new Map(preview.series.map(({ tracker }) => [tracker.tag, tracker])));
  const all = $derived(selected.length === suggestions.length);
</script>

{#if suggestions.length}
  <section class="grid min-w-0 gap-2">
    <div class="flex flex-wrap items-center justify-between gap-x-2">
      <h3 class="text-base font-bold">Suggested questions</h3>
      <button
        class="py-2 font-semibold text-primary"
        onclick={() => (selected = all ? [] : suggestions.map((item) => item.link))}
      >
        {all ? "Clear all" : "Select all"}
      </button>
    </div>
    <p class="text-muted">
      You logged these trackers when a timer stopped or within 3 minutes afterward. Choose which to
      ask about next time.
    </p>
    {#each groups as [timer, items] (timer)}
      {const source = $derived(fields.get(timer))}
      <fieldset class="min-w-0 rounded-xl border border-line bg-card px-3 pb-1">
        <legend class="sr-only">After stopping {source?.label}</legend>
        <p class="py-2 font-bold wrap-anywhere">{source?.emoji} After stopping {source?.label}</p>
        {#each items as { link, together, stops } (link.tag)}
          {const field = $derived(fields.get(link.tag))}
          <label class="flex min-h-12 cursor-pointer items-center gap-3 border-t border-line py-2">
            <input
              type="checkbox"
              class="size-5 shrink-0 accent-primary"
              value={link}
              bind:group={selected}
            />
            <span class="min-w-0 flex-1 wrap-anywhere">
              {field?.label} <span class="text-xs font-normal text-muted">#{link.tag}</span>
            </span>
            <span class="text-xs font-medium text-muted tabular-nums">
              {together} of {stops} stops
            </span>
          </label>
        {/each}
      </fieldset>
    {/each}
  </section>
{/if}
