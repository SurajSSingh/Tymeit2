<script lang="ts">
  import { ChevronRight, NotebookPen, Search } from "@lucide/svelte";

  import type { Entry } from "../platform/backend.ts";
  import { time, type Journal } from "./journal.svelte.ts";
  let {
    journal,
    edit,
    compact = false,
  }: { journal: Journal; edit: (entry: Entry) => void; compact?: boolean } = $props();
  let query = $state("");
  let limit = $state(50);
  const entries = $derived(journal.view?.entries ?? []);
  const filtered = $derived(
    entries.filter((e) =>
      compact
        ? e.at >= (journal.days.at(-2) ?? 0) && e.at < (journal.days.at(-1) ?? 0)
        : e.text.toLowerCase().includes(query.trim().toLowerCase()),
    ),
  );
  const empty = $derived(
    query
      ? "No matching entries."
      : compact
        ? "No entries for this day yet."
        : "Your entries will appear here.",
  );
  const visible = $derived(filtered.slice(0, compact ? 4 : limit));
</script>

{#if compact}
  <h2 class="mb-3 mt-7 text-lg font-bold">Recent entries</h2>
{:else}
  <label class="panel mb-5 flex items-center gap-3 p-4 text-muted">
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
<div class="panel divide-y divide-line overflow-hidden">
  {#each visible as e (e.id)}
    <button
      class="flex w-full items-center gap-4 px-5 py-4 text-left hover:bg-canvas"
      onclick={() => edit(e)}
    >
      <span class="shrink-0 text-xs font-medium text-muted tabular-nums">
        {#if !compact}<span class="block text-ink">
            {new Date(e.at).toLocaleDateString([], {
              month: "short",
              day: "numeric",
              year: "numeric",
            })}
          </span>{/if}
        {time(e.at)}
      </span>
      <span class="min-w-0 flex-1 whitespace-pre-wrap wrap-anywhere">
        {#each e.text.split(/([#@+][^\s]+)/u) as word}<span
            class={/^[#@+]/u.test(word) ? "text-primary" : ""}
          >
            {word}
          </span>{/each}
      </span>
      <ChevronRight size={16} class="text-muted" />
    </button>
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
