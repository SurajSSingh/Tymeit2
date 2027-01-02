<script lang="ts">
  import type { Tracker } from "../platform/backend.ts";
  let {
    tracker,
    prompt,
    value,
    change,
  }: {
    tracker: Tracker;
    prompt: string;
    value: string;
    change: (value: string) => void;
  } = $props();
  const initial = $derived(tracker.preset ?? tracker.min);
  const display = $derived(value ? value + " ×" : String(tracker.preset ?? "—"));
</script>

<div class="flex items-center gap-3">
  <span class="text-sm text-muted">{tracker.min}</span>
  <input
    class="h-11 min-w-0 flex-1 accent-primary"
    type="range"
    aria-label={prompt}
    min={tracker.min}
    max={tracker.max}
    step={tracker.step}
    value={value || initial}
    aria-valuetext={value || "Unanswered"}
    oninput={(event) => change(event.currentTarget.value)}
    onclick={(event) => change(event.currentTarget.value)}
  />
  <span class="text-sm text-muted">{tracker.max}</span>
  <button
    class="min-h-11 min-w-16 rounded-xl bg-soft px-2 font-bold text-primary"
    type="button"
    aria-pressed={Boolean(value)}
    aria-label={value ? "Clear " + prompt : "Use " + initial + " for " + prompt}
    onclick={() => change(value ? "" : String(initial))}
  >
    {display}
  </button>
</div>
