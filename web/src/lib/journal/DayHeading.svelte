<script lang="ts">
  import { CalendarDays, ChevronLeft, ChevronRight } from "@lucide/svelte";

  import { type Journal, localDate, today } from "./journal.svelte.ts";
  let {
    journal,
    tab,
    date,
    current,
    changeDate,
  }: {
    journal: Journal;
    tab: string;
    date: string;
    current: boolean;
    changeDate: (value: string) => Promise<void>;
  } = $props();
  const day = $derived(new Date(journal.day + "T12:00"));
  const label = $derived(
    day.toLocaleDateString([], {
      month: "short",
      day: "numeric",
      year: "numeric",
    }),
  );
  function jump(offset: number) {
    const d = new Date(day);
    void changeDate(localDate(d.setDate(d.getDate() + offset)).slice(0, 10));
  }
</script>

<div class={["flex min-w-0 items-center gap-1 sm:gap-3", tab !== "Track" && "flex-1"]}>
  <h2 class={["text-xl font-bold tracking-tight", tab === "Track" && "sr-only"]}>
    {tab}
  </h2>
  {#if tab === "Track" || tab === "Stats"}
    <div class="flex min-w-0 items-center sm:ml-auto">
      <button class="icon" aria-label="Previous day" onclick={() => jump(-1)}>
        <ChevronLeft size={18} />
      </button>
      <label
        class="relative flex min-w-0 items-center gap-2 rounded-lg px-1 py-2 text-sm font-semibold hover:bg-card"
      >
        <CalendarDays size={17} class="text-primary" />
        <span class={["truncate", current && tab === "Track" && "hidden sm:block"]}>
          {current ? "Today" : label}
        </span>
        <input
          type="date"
          aria-label="Select date"
          class="absolute inset-0 h-full w-full cursor-pointer opacity-0"
          value={journal.day}
          max={date}
          onchange={(e) => void changeDate(e.currentTarget.value)}
          onclick={(e) => e.currentTarget.showPicker?.()}
        />
      </label>
      <button class="icon" aria-label="Next day" disabled={current} onclick={() => jump(1)}>
        <ChevronRight size={18} />
      </button>
    </div>
    {#if !current}
      <button class="text-sm font-semibold text-primary" onclick={() => void changeDate(today())}>
        Today
      </button>
    {/if}
  {/if}
</div>
