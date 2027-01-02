<script lang="ts">
  import { EllipsisVertical, Play, Square } from "@lucide/svelte";

  import type { Tracker, Series } from "../platform/backend.ts";
  import { duration } from "./journal.svelte.ts";
  let {
    series,
    now,
    current,
    color,
    busy,
    edit,
    log,
  }: {
    series: Series;
    now: number;
    current: boolean;
    color: number;
    busy: boolean;
    edit: (tracker: Tracker) => void;
    log: (tracker: Tracker) => void;
  } = $props();
  const t = $derived(series.tracker);
  const running = $derived(t.started > 0 && current);
  const activeTile = $derived(Boolean(series.counts.at(-1)) || running);
  function summary() {
    const total = series.days.at(-1) ?? 0;
    if (t.kind === "Timer") return duration(running ? (now - t.started) / 1000 : total);
    return (
      (t.mean && t.kind !== "Scale" ? "Avg. " : "") +
      Number(total.toFixed(2)) +
      (t.unit ? " " + t.unit : "")
    );
  }
</script>

<div class={["tile", { recorded: activeTile }]} data-color={color}>
  <button
    class="flex h-full min-h-32 w-full flex-col items-start justify-between gap-2 p-3 text-left sm:min-h-36 sm:p-3.5"
    title={t.label}
    disabled={busy}
    onclick={() => log(t)}
  >
    <span class="text-[2.1rem] leading-none sm:text-[2.25rem]" aria-hidden="true">
      {t.emoji || "🏷️"}
    </span>
    <span class="flex w-full items-center justify-between gap-1">
      <span class="min-w-0">
        <strong
          class="block truncate text-[1.05rem] leading-tight font-bold tracking-tight min-[380px]:text-lg sm:text-xl"
        >
          {t.label}
        </strong>
        {#if activeTile}
          <span class="block truncate text-base leading-tight font-bold tabular-nums">
            {summary()}
          </span>
        {/if}
      </span>
      {#if t.kind === "Timer" && current}
        <span class="timer-action">
          {#if running}<Square size={13} fill="currentColor" /><span class="sr-only">
              Stop timer
            </span>
          {:else}<Play size={14} fill="currentColor" /><span class="sr-only">
              Start timer
            </span>{/if}
        </span>
      {/if}
    </span>
  </button>
  <button
    class={["absolute top-0.5 right-0.5", t.started ? "px-3 py-2 text-sm font-semibold" : "icon"]}
    aria-label={(t.started ? "Cancel timer " : "Edit ") + t.label}
    onclick={() => edit(t)}
  >
    {#if t.started}Cancel{:else}<EllipsisVertical size={21} />{/if}
  </button>
</div>
