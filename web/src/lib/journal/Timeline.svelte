<script lang="ts">
  import { NotebookPen, Search } from "@lucide/svelte";

  import type { Entry } from "../platform/backend.ts";
  import EntryCard from "./EntryCard.svelte";
  import { localDate, type Journal } from "./journal.svelte.ts";
  let {
    journal,
    edit,
    compact = false,
  }: { journal: Journal; edit: (entry: Entry) => void; compact?: boolean } = $props();
  let query = $state("");
  let limit = $state(50);
  const entries = $derived((compact && journal.view?.recent) || journal.view?.entries || []);
  const search = $derived(query.trim().toLowerCase());
  const filtered = $derived.by(() => {
    if (!compact)
      return search ? entries.filter((e) => e.text.toLowerCase().includes(search)) : entries;
    const start = journal.days.at(-2) ?? 0;
    const end = journal.days.at(-1) ?? 0;
    const recent: Entry[] = [];
    for (const entry of entries) {
      if (entry.at < start || recent.length === 4) break;
      if (entry.at < end) recent.push(entry);
    }
    return recent;
  });
  const empty = $derived(
    query
      ? "No matching entries."
      : compact
        ? "No entries for this day yet."
        : "Your entries will appear here.",
  );
  function startsDay(entry: Entry, previous?: Entry) {
    return (
      !compact &&
      (!previous || localDate(previous.at).slice(0, 10) !== localDate(entry.at).slice(0, 10))
    );
  }
  const visible = $derived(filtered.slice(0, compact ? 4 : limit));
</script>

{#if compact}
  <h2 class="mb-2 mt-6 text-sm font-bold text-muted">Recent entries</h2>
{:else}
  <label class="mb-5 flex items-center gap-3 rounded-xl bg-input px-3 py-2.5 text-muted">
    <Search size={20} /><input
      type="search"
      class="w-full text-ink outline-none"
      aria-label="Search timeline"
      placeholder="Search all notes, #tags, @people or +contexts"
      bind:value={query}
      oninput={() => (limit = 50)}
    />
  </label>
{/if}
<div class="grid gap-3">
  {#each visible as e, i (e.id)}
    {#if startsDay(e, visible[i - 1])}
      <h3 class="mt-2 text-xl font-bold tracking-tight">
        {new Date(e.at).toLocaleDateString([], {
          weekday: "short",
          month: "short",
          day: "numeric",
          year: "numeric",
        })}
      </h3>
    {/if}
    <EntryCard entry={e} {compact} {edit} />
  {:else}
    <p class="flex items-center justify-center gap-2 px-4 py-6 text-sm text-muted">
      <NotebookPen size={18} />{empty}
    </p>
  {/each}
  {#if !compact && filtered.length > limit}<button
      class="btn w-full text-primary"
      onclick={() => (limit += 50)}
    >
      Show more
    </button>{/if}
</div>
