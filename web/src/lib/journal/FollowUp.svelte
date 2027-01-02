<script lang="ts">
  import { CircleCheck } from "@lucide/svelte";
  import { SvelteMap } from "svelte/reactivity";

  import type { Tracker } from "../platform/backend.ts";
  import AnswerField from "./AnswerField.svelte";
  import { duration, time, type Journal } from "./journal.svelte.ts";

  let {
    journal,
    owner,
    id,
    at,
    close,
  }: {
    journal: Journal;
    owner: Tracker;
    id: string;
    at: number;
    close: () => void;
  } = $props();
  const survey = $derived(owner.kind === "Note");
  const fields = $derived(survey ? owner.after : journal.view?.report.questions);
  const values = new SvelteMap<string, string>();
  function answer(tag: string, value: string) {
    if (value.trim()) values.set(tag, value);
    else values.delete(tag);
  }
  let confirming = $state(false);
  async function save(mode: "save" | "review") {
    const answers = Array.from(values, ([tag, value]) => ({ tag, value }));
    const data = { tag: owner.tag, id, answers };
    if (mode === "review") {
      if (await journal.review({ type: "Answer", ...data })) close();
    } else if (
      await journal.run(survey ? { type: "Survey", ...data, at } : { type: "Answer", ...data })
    )
      close();
  }
</script>

{#if !survey}
  <div class="mb-5 flex flex-wrap items-center justify-between gap-2 rounded-xl bg-soft px-4 py-3">
    <div>
      <p class="flex items-center gap-1.5 text-sm font-bold text-primary">
        <CircleCheck size={16} /> Time saved
      </p>
      <p class="mt-0.5 text-xs text-muted">{time(owner.started)} – {time(at)}</p>
    </div>
    <p class="text-2xl font-bold tracking-tight tabular-nums">
      {duration((at - owner.started) / 1000)}
    </p>
  </div>
{/if}
<form
  class="grid gap-5"
  onsubmit={(event) => {
    event.preventDefault();
    void save("save");
  }}
>
  {#each fields ?? [] as question (question.tag)}
    {const tracker = $derived(
      journal.view?.series.find((s) => s.tracker.tag === question.tag)?.tracker,
    )}
    {#if tracker}
      <AnswerField
        {tracker}
        {survey}
        prompt={question.prompt.trim() || tracker.label}
        value={values.get(question.tag) ?? ""}
        change={(value) => answer(question.tag, value)}
      />
    {/if}
  {/each}
  {#if !survey}
    <button
      type="button"
      class="btn new"
      disabled={journal.busy || !values.size || Boolean(journal.draft)}
      onclick={() => void save("review")}
    >
      {journal.draft ? "Finish the previous draft first" : "Edit in What’s up?"}
    </button>
  {/if}
  <div class="flex gap-3 pt-1">
    <button
      type="button"
      class="btn px-5 font-semibold text-muted"
      disabled={journal.busy}
      onclick={close}
    >
      {survey ? "Cancel" : "Skip"}
    </button>
    <button class="btn primary flex-1 disabled:opacity-50" disabled={journal.busy || !values.size}>
      {survey ? "Save survey" : "Save now"}
    </button>
  </div>
</form>
{#if !survey}
  <div class="mt-3 text-center text-sm">
    {#if confirming}
      <p>Remove this saved duration and discard these answers?</p>
      <button class="btn" onclick={() => (confirming = false)}>Keep session</button>
      <button
        class="btn text-red-600"
        disabled={journal.busy}
        onclick={async () => {
          if (await journal.run({ type: "Delete", id })) close();
        }}
      >
        Confirm discard
      </button>
    {:else}
      <p class="text-muted">Closing keeps the time without answers.</p>
      <button class="btn text-red-600" onclick={() => (confirming = true)}>Discard session</button>
    {/if}
  </div>
{/if}
