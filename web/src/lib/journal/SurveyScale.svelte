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
    value={value || tracker.min}
    aria-valuetext={value || "Unanswered"}
    oninput={(event) => change(event.currentTarget.value)}
    onclick={(event) => change(event.currentTarget.value)}
  />
  <span class="text-sm text-muted">{tracker.max}</span>
  <button
    class="min-h-11 min-w-16 rounded-xl bg-soft px-2 font-bold text-primary"
    type="button"
    aria-label={value ? "Clear " + prompt : "Use minimum for " + prompt}
    onclick={() => change(value ? "" : String(tracker.min))}
  >
    {value ? value + " ×" : "—"}
  </button>
</div>
