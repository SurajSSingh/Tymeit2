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
  const heading = $derived(
    tab === "Track" ? (current ? "Today" : day.toLocaleDateString([], { weekday: "long" })) : tab,
  );
  function jump(offset: number) {
    const d = new Date(day);
    void changeDate(localDate(d.setDate(d.getDate() + offset)).slice(0, 10));
  }
</script>

<div class="mb-5 flex items-center justify-between gap-2">
  <div class="flex flex-col gap-0.5 sm:flex-row sm:items-baseline sm:gap-4">
    <h2 class="text-[1.9rem] leading-tight font-bold tracking-[-0.045em] sm:text-[2.12rem]">
      {heading}
    </h2>
    {#if tab === "Track" || tab === "Stats"}
      <span class="text-sm font-medium text-muted sm:text-base">
        {day.toLocaleDateString("en-US", {
          weekday: current || tab === "Stats" ? "long" : undefined,
          month: "long",
          day: "numeric",
          year: current ? undefined : "numeric",
        })}
      </span>
    {/if}
  </div>
  {#if tab === "Track" || tab === "Stats"}
    <div class="flex items-center gap-1">
      {#if !current}<button
          class="mr-2 text-sm font-semibold text-primary"
          onclick={() => void changeDate(today())}
        >
          Today
        </button>{/if}
      <div class="flex rounded-xl border border-line bg-card">
        <button class="icon" aria-label="Previous day" onclick={() => jump(-1)}>
          <ChevronLeft size={19} />
        </button>
        <label class="icon relative">
          <CalendarDays size={18} /><input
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
          <ChevronRight size={19} />
        </button>
      </div>
    </div>
  {/if}
</div>
