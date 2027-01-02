<script lang="ts">
  import { CircleCheck } from "@lucide/svelte";
  import { SvelteMap } from "svelte/reactivity";

  import type { Tracker } from "../platform/backend.ts";
  import AnswerField from "./AnswerField.svelte";
  import { duration, time, type Journal } from "./journal.svelte.ts";

  let {
    journal,
    timer,
    id,
    at,
    close,
  }: {
    journal: Journal;
    timer: Tracker;
    id: string;
    at: number;
    close: () => void;
  } = $props();
  const values = new SvelteMap<string, string>();
  function answer(tag: string, value: string) {
    if (value.trim()) values.set(tag, value);
    else values.delete(tag);
  }
  async function save() {
    const answers = Array.from(values, ([tag, value]) => ({ tag, value }));
    if (await journal.run({ type: "Answer", tag: timer.tag, id, answers })) close();
  }
</script>

<div class="mb-5 flex flex-wrap items-center justify-between gap-2 rounded-xl bg-soft px-4 py-3">
  <div>
    <p class="flex items-center gap-1.5 text-sm font-bold text-primary">
      <CircleCheck size={16} /> Time saved
    </p>
    <p class="mt-0.5 text-xs text-muted">{time(timer.started)} – {time(at)}</p>
  </div>
  <p class="text-2xl font-bold tracking-tight tabular-nums">
    {duration((at - timer.started) / 1000)}
  </p>
</div>
<form
  class="grid gap-5"
  onsubmit={(event) => {
    event.preventDefault();
    void save();
  }}
>
  {#each journal.view?.report.questions ?? [] as question (question.tag)}
    {const tracker = $derived(
      journal.view?.series.find((s) => s.tracker.tag === question.tag)?.tracker,
    )}
    {#if tracker}
      <AnswerField
        {tracker}
        prompt={question.prompt.trim() || tracker.label}
        value={values.get(question.tag) ?? ""}
        change={(value) => answer(question.tag, value)}
      />
    {/if}
  {/each}
  <div class="flex gap-3 pt-1">
    <button
      type="button"
      class="btn px-5 font-semibold text-muted"
      disabled={journal.busy}
      onclick={close}
    >
      Skip
    </button>
    <button class="btn primary flex-1 disabled:opacity-50" disabled={journal.busy || !values.size}>
      Save answers
    </button>
  </div>
</form>
