<script lang="ts">
  import { Plus, Search, X } from "@lucide/svelte";
  import type { Snippet } from "svelte";

  import type { Tracker } from "../platform/backend.ts";
  import type { Journal } from "./journal.svelte.ts";
  import TrackerTile from "./TrackerTile.svelte";
  let {
    dateControls,
    mobileImport,
    journal,
    now,
    current,
    edit,
    log,
  }: {
    dateControls: Snippet;
    mobileImport: Snippet;
    journal: Journal;
    now: number;
    current: boolean;
    edit: (t?: Tracker) => void;
    log: (t: Tracker) => void;
  } = $props();
  let query = $state("");
  let selected = $state("");
  const series = $derived(journal.view?.series ?? []);
  const boards = $derived([...new Set(series.map((s) => s.tracker.board).filter(Boolean))]);
  const active = $derived(boards.includes(selected) ? selected : "");
  const matching = $derived(
    series
      .map((item, index) => ({ item, color: index % 12 }))
      .filter(
        ({ item: { tracker: t } }) =>
          (!active || t.board === active) &&
          (t.label + " #" + t.tag).toLowerCase().includes(query.trim().toLowerCase()),
      ),
  );
  const showAddTile = $derived(!query && matching.length > 0);
</script>

<div
  class="top-0 z-10 [@media(height>=550px)]:sticky mb-2 flex flex-wrap items-center gap-2 bg-canvas py-3 md:mb-3 md:gap-3"
>
  <button class="icon add" aria-label="Add tracker" title="Add tracker" onclick={() => edit()}>
    <Plus size={27} />
  </button>
  <div class="boards" role="group" aria-label="Boards">
    {#each ["", ...boards] as board (board)}
      <button
        class="chip board"
        title={board || "All trackers"}
        aria-pressed={board === active}
        onclick={() => (selected = board)}
      >
        <span class="truncate">{board || "All"}</span>
      </button>
    {/each}
  </div>
  {@render mobileImport()}
  <div
    class={[
      "flex w-full items-center gap-1 md:ml-auto md:w-auto md:gap-3",
      !current && "max-md:flex-col",
    ]}
  >
    <div class="order-last md:order-first">{@render dateControls()}</div>
    <div
      class={[
        "flex h-10 min-w-0 items-center gap-2 rounded-lg bg-input px-3 text-muted focus-within:ring-2 focus-within:ring-primary md:w-48",
        current ? "flex-1" : "w-full",
      ]}
    >
      <Search size={18} />
      <input
        class="min-w-0 flex-1 text-base text-ink outline-none placeholder:text-muted"
        aria-label="Filter trackers"
        placeholder="Search…"
        bind:value={query}
      />
      {#if query}
        <button
          aria-label="Clear search"
          class="grid size-8 place-items-center"
          onclick={() => (query = "")}
        >
          <X size={18} />
        </button>
      {/if}
    </div>
  </div>
</div>
<div class="grid grid-cols-2 gap-3 sm:grid-cols-3 md:grid-cols-4 lg:gap-6 xl:grid-cols-5">
  {#each matching as { item, color } (item.tracker.tag)}
    <TrackerTile series={item} {current} {now} {edit} {log} busy={journal.busy} {color} />
  {:else}
    <p class="col-span-full py-10 text-center text-muted">
      No trackers here. Add one or try a different search.
    </p>
  {/each}
  {#if showAddTile}
    <button
      class="grid min-h-32 place-items-center rounded-2xl border border-muted/30 text-muted hover:border-primary hover:text-primary sm:min-h-36"
      aria-label="Create tracker"
      onclick={() => edit()}
    >
      <Plus />
    </button>
  {/if}
</div>
