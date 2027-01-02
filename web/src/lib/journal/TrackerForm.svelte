<script lang="ts">
  import { Trash2 } from "@lucide/svelte";
  import { untrack } from "svelte";

  import type { Tracker } from "../platform/backend.ts";
  import type { Journal } from "./journal.svelte.ts";
  import Questions from "./Questions.svelte";
  let {
    journal,
    initial,
    close,
  }: { journal: Journal; initial: Tracker | undefined; close: () => void } = $props();
  const defaults: Tracker = {
    tag: "",
    label: "",
    emoji: "✨",
    kind: "Count",
    unit: "",
    min: 1,
    max: 5,
    step: 1,
    board: "Personal",
    picks: [],
    mean: false,
    started: 0,
  };
  let t = $state({ ...untrack(() => initial ?? defaults) });
  let choices = $state(untrack(() => t.picks.join(", ")));
  let questions = $state(untrack(() => structuredClone(initial?.after ?? [])));
  let removing = $state(false);
  async function save() {
    const picks = choices
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);
    if (t.kind !== "Scale") delete t.preset;
    const after = t.kind === "Timer" || t.kind === "Note" ? $state.snapshot(questions) : [];
    if (await journal.run({ ...t, after, picks, type: initial ? "Update" : "Create" })) close();
  }
</script>

<form
  class="grid gap-4"
  onsubmit={(e) => {
    e.preventDefault();
    void save();
  }}
>
  <div class="flex gap-3">
    <label class="w-20">
      Icon<input class="field text-center" maxlength="16" bind:value={t.emoji} required />
    </label>
    <label class="flex-1">
      Name<input
        class="field"
        placeholder="Swimming"
        bind:value={t.label}
        required
        oninput={(e) => {
          if (!initial)
            t.tag = e.currentTarget.value
              .trim()
              .toLowerCase()
              .replaceAll(/[^\p{L}\p{N}]+/gu, "_");
        }}
      />
    </label>
  </div>
  <div class="grid grid-cols-2 gap-3">
    <label>
      Tag without #<input class="field" required bind:value={t.tag} disabled={!!initial} />
    </label>
    <label>Board<input class="field" required bind:value={t.board} list="boards" /></label>
    <datalist id="boards">
      {#each new Set(journal.view?.series.map((s) => s.tracker.board)) as board (board)}<option
          value={board}
        ></option>{/each}
    </datalist>
  </div>
  <label>
    Tracker type<select
      class="field"
      bind:value={t.kind}
      onchange={(e) => {
        t.mean = e.currentTarget.value === "Scale";
      }}
    >
      {#each ["Count", "Number", "Scale", "Timer", "Choice", "Note"] as kind (kind)}<option>
          {kind}
        </option>{/each}
    </select>
  </label>
  {#if t.kind === "Scale"}
    <div class="grid grid-cols-3 gap-2">
      <label>Min<input class="field" type="number" step="any" required bind:value={t.min} /></label>
      <label>Max<input class="field" type="number" step="any" required bind:value={t.max} /></label>
      <label>
        Step<input class="field" type="number" step="any" required bind:value={t.step} />
      </label>
    </div>
    <label>
      Default value (optional)
      <input
        class="field"
        type="number"
        min={t.min}
        max={t.max}
        step={t.step}
        placeholder={String(t.min)}
        bind:value={t.preset}
      />
    </label>
  {:else if t.kind === "Timer" || t.kind === "Note"}
    <Questions survey={t.kind === "Note"} {journal} bind:questions exclude={t.tag} />
  {:else if t.kind === "Choice"}
    <label>Choices, separated by commas<input class="field" required bind:value={choices} /></label>
  {:else if t.kind === "Count" || t.kind === "Number"}
    <label>Unit<input class="field" placeholder="cups" bind:value={t.unit} /></label>
  {/if}
  {#if t.kind === "Scale" || t.kind === "Number"}
    <label class="flex items-center gap-2">
      <input type="checkbox" bind:checked={t.mean} />Show the daily average
    </label>
  {/if}
  <button class="btn primary" disabled={journal.busy}>Save tracker</button>
  {#if initial}
    {#if removing}
      <p class="text-sm">Your notes will stay in the timeline.</p>
      <button
        type="button"
        class="btn text-red-600"
        onclick={async () => {
          if (await journal.run({ type: "Remove", tag: t.tag })) close();
        }}
      >
        Confirm removal
      </button>
    {:else}
      <button type="button" class="btn text-red-600" onclick={() => (removing = true)}>
        <Trash2 /> Remove tracker
      </button>
    {/if}
  {/if}
</form>
