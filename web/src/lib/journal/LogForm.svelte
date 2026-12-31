<script lang="ts">
  import { untrack } from "svelte";

  import type { Tracker, Entry } from "../platform/backend.ts";
  import Intervals from "./Intervals.svelte";
  import { localDate, type Journal } from "./journal.svelte.ts";
  let {
    journal,
    tracker,
    entry,
    at,
    close,
  }: {
    journal: Journal;
    tracker: Tracker | undefined;
    entry: Entry | undefined;
    at: number;
    close: () => void;
  } = $props();
  let when = $state(untrack(() => localDate(at)));
  let text = $state(untrack(() => entry?.text ?? ""));
  let value = $state(untrack(() => (tracker?.kind === "Scale" ? tracker.min : 1)));
  let choice = $state(untrack(() => tracker?.picks[0] ?? ""));
  let removing = $state(false);
  async function remove() {
    if (!entry) return;
    if (!removing) {
      removing = true;
      return;
    }
    if (await journal.run({ type: "Delete", id: entry.id })) close();
  }
  function tag(t: Tracker) {
    if (t.kind === "Note" || t.kind === "Count") return "#" + t.tag;
    const amount = t.kind === "Choice" ? choice : value;
    return "#" + t.tag + "(" + String(amount) + ")";
  }
  async function save() {
    const stamp = when === localDate(at) ? at : new Date(when).getTime();
    const content = tracker ? [tag(tracker), text].join(" ").trim() : text;
    if (
      await journal.run({
        type: entry ? "Edit" : "Add",
        id: entry?.id ?? crypto.randomUUID(),
        at: stamp,
        text: content,
      })
    )
      close();
  }
</script>

<Intervals {journal} {entry} />
<form
  class="grid gap-4"
  onsubmit={(e) => {
    e.preventDefault();
    void save();
  }}
>
  {#if tracker?.kind === "Scale"}
    <label class="flex flex-col gap-3">
      <span class="text-center text-3xl text-primary">{value}</span>
      <input
        type="range"
        aria-label={tracker.label}
        class="w-full accent-primary"
        min={tracker.min}
        max={tracker.max}
        step={tracker.step}
        bind:value
      />
      <span class="flex justify-between"><span>{tracker.min}</span><span>{tracker.max}</span></span>
    </label>
  {:else if tracker?.kind === "Choice"}
    <label>
      Choose<select class="field" bind:value={choice}>
        {#each tracker.picks as pick}<option>{pick}</option>{/each}
      </select>
    </label>
  {:else if tracker?.kind === "Number" || tracker?.kind === "Timer"}
    <label>
      Amount {tracker.kind === "Timer" ? "in seconds" : tracker.unit}<input
        class="field"
        type="number"
        min={tracker.kind === "Timer" ? 0 : undefined}
        step="any"
        required
        bind:value
      />
    </label>
  {/if}
  <label>
    Note<textarea
      class="field"
      rows="3"
      required={!tracker || tracker.kind === "Note"}
      bind:value={text}
      placeholder="What’s up?"></textarea>
  </label>
  <label>
    Date and time<input type="datetime-local" class="field" bind:value={when} required />
  </label>
  <button class="btn primary" disabled={journal.busy}>
    {entry ? "Save changes" : "Save entry"}
  </button>
  {#if entry}
    <button type="button" class="btn text-red-600" onclick={() => void remove()}>
      {removing ? "Confirm deletion" : "Delete entry"}
    </button>
  {/if}
</form>
