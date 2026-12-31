<script lang="ts">
  import {
    Ellipsis,
    Plus,
    Play,
    Square,
    Search,
    SlidersHorizontal,
    PenLine,
    X,
  } from "@lucide/svelte";

  import type { Tracker, Series } from "../platform/backend.ts";
  import { duration, type Journal } from "./journal.svelte.ts";
  let {
    journal,
    now,
    current,
    edit,
    log,
  }: {
    journal: Journal;
    now: number;
    current: boolean;
    edit: (t?: Tracker) => void;
    log: (t: Tracker) => void;
  } = $props();
  let query = $state("");
  let searching = $state(false);
  let selected = $state("");
  const series = $derived(journal.view?.series ?? []);
  const boards = $derived([...new Set(series.map((s) => s.tracker.board).filter(Boolean))]);
  const active = $derived(boards.includes(selected) ? selected : "");
  const matching = $derived(
    series.filter(
      ({ tracker: t }) =>
        (!active || t.board === active) &&
        (t.label + " #" + t.tag).toLowerCase().includes(query.trim().toLowerCase()),
    ),
  );
  function action(kind: Tracker["kind"], running: boolean, isToday: boolean) {
    if (running) return Square;
    if (kind === "Timer" && isToday) return Play;
    if (kind === "Note") return PenLine;
    return kind === "Scale" || kind === "Choice" ? SlidersHorizontal : Plus;
  }
  function summary({ tracker: t, days, counts }: Series, stamp: number) {
    const total = days.at(-1) ?? 0;
    if (t.kind === "Timer")
      return duration(t.started && current ? (stamp - t.started) / 1000 : total);
    if (!counts.at(-1)) {
      if (t.kind === "Scale") return "Rate " + t.min + "–" + t.max;
      if (t.kind === "Note") return "Add a note";
      if (t.kind === "Choice") return "Choose";
    }
    return (
      (t.mean && counts.at(-1) ? "Avg. " : "") +
      Number(total.toFixed(2)) +
      " " +
      (t.unit || "logged")
    );
  }
</script>

<div class="mb-4 flex flex-wrap items-center justify-between gap-3">
  <div class="order-2 flex w-full gap-1 overflow-x-auto sm:order-1 sm:w-auto sm:max-w-[68%]">
    {#each ["", ...boards] as board (board)}
      <button class="chip board" aria-pressed={board === active} onclick={() => (selected = board)}>
        {board || "All trackers"}
      </button>
    {/each}
  </div>
  <div class="flex w-full items-center justify-between gap-2 sm:order-2 sm:w-auto">
    <h2 class="text-lg font-bold sm:hidden">Trackers</h2>
    <div class="flex items-center gap-2">
      <button
        class="icon"
        aria-label="Search trackers"
        aria-pressed={searching}
        onclick={() => {
          searching = !searching;
          query = "";
        }}
      >
        {#if searching}<X />{:else}<Search size={20} />{/if}
      </button>
      <button class="btn new" onclick={() => edit()}><Plus />Add tracker</button>
    </div>
  </div>
</div>
{#if searching}<input
    class="field mb-4"
    type="search"
    aria-label="Filter trackers"
    placeholder="Find a tracker by name or #tag"
    bind:value={query}
  />{/if}
<div class="grid grid-cols-2 gap-3 sm:grid-cols-3 sm:gap-4 lg:grid-cols-4">
  {#each matching as s (s.tracker.tag)}
    {const t = $derived(s.tracker)}
    {const running = $derived(t.started > 0 && current)}
    <div class={["tile", { running }]} data-color={series.indexOf(s) % 12}>
      <button
        class="flex h-full w-full flex-col items-start justify-between gap-3 p-4 text-left sm:p-5"
        disabled={journal.busy}
        onclick={() => log(t)}
      >
        <span class="text-[2rem] leading-none sm:text-[2.25rem]" aria-hidden="true">
          {t.emoji || "🏷️"}
        </span>
        <span class="flex w-full items-end justify-between gap-1">
          <span class="min-w-0">
            <strong
              class="block truncate text-[1.06rem] font-bold tracking-tight sm:text-[1.16rem]"
            >
              {t.label}
            </strong>
            <span class="mt-0.5 block truncate text-[0.84rem] font-medium tabular-nums opacity-80">
              {summary(s, now)}
            </span>
          </span>
          <span class="action">
            {const Icon = $derived(action(t.kind, running, current))}
            <Icon size={18} fill={t.kind === "Timer" && current ? "currentColor" : "none"} />
          </span>
        </span>
      </button>
      <button
        class="icon absolute top-1.5 right-2"
        aria-label={"Edit " + t.label}
        onclick={() => edit(t)}
      >
        <Ellipsis size={21} />
      </button>
    </div>
  {:else}
    <p class="col-span-full py-10 text-center text-muted">
      No trackers here. Add one or try a different search.
    </p>
  {/each}
</div>
