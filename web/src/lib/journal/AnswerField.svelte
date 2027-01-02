<script lang="ts">
  import type { Tracker } from "../platform/backend.ts";
  import SurveyScale from "./SurveyScale.svelte";
  let {
    tracker,
    survey,
    prompt,
    value,
    change,
  }: {
    tracker: Tracker;
    survey: boolean;
    prompt: string;
    value: string;
    change: (value: string) => void;
  } = $props();

  function options(t: Tracker) {
    if (t.kind === "Choice") return t.picks;
    if (t.kind !== "Scale") return [];
    const count = Math.floor((t.max - t.min) / t.step + 1e-9) + 1;
    if (count > 12) return [];
    return Array.from({ length: count }, (_, i) =>
      String(Number((t.min + i * t.step).toPrecision(12))),
    );
  }
  function numberField(t: Tracker) {
    if (t.kind === "Scale")
      return {
        min: t.min,
        max: t.max,
        step: t.step,
        placeholder: t.min + " – " + t.max,
      };
    const placeholder = t.unit || "Amount";
    return t.kind === "Count" ? { min: 0, step: 1, placeholder } : { step: "any", placeholder };
  }

  const picks = $derived(options(tracker));
  const scale = $derived(tracker.kind === "Scale");
  const slider = $derived(scale && (survey || tracker.preset !== undefined));
  const padding = $derived(scale ? "px-1" : "px-3");
  const columns = $derived(picks.length > 6 ? Math.ceil(picks.length / 2) : picks.length);
</script>

<fieldset class="min-w-0">
  <legend class="mb-2 flex w-full flex-wrap items-center gap-x-2 gap-y-1 font-bold wrap-anywhere">
    <span aria-hidden="true">{tracker.emoji}</span>
    <span>{prompt}</span>
    <span class="text-xs font-medium text-muted">#{tracker.tag}</span>
  </legend>
  {#if slider}
    <SurveyScale {tracker} {prompt} {value} {change} />
  {:else if picks.length}
    <div
      class={scale ? "grid gap-1.5" : "flex flex-wrap gap-2"}
      style:grid-template-columns={scale ? "repeat(" + columns + ", minmax(0, 1fr))" : undefined}
    >
      {#each picks as pick}
        <button
          type="button"
          class={[
            "min-h-11 min-w-0 rounded-xl border border-line bg-card font-semibold wrap-anywhere hover:border-primary aria-pressed:border-primary aria-pressed:bg-primary aria-pressed:text-card",
            padding,
          ]}
          aria-pressed={pick === value}
          onclick={() => change(pick === value ? "" : pick)}
        >
          {pick}
        </button>
      {/each}
    </div>
  {:else if tracker.kind === "Note"}
    <textarea
      class="field"
      aria-label={prompt}
      rows="2"
      placeholder="Add details…"
      oninput={(event) => change(event.currentTarget.value)}></textarea>
  {:else}
    <input
      class="field"
      aria-label={prompt}
      type="number"
      {...numberField(tracker)}
      oninput={(event) => change(event.currentTarget.value)}
    />
  {/if}
</fieldset>
