<script lang="ts">
  import { X } from "@lucide/svelte";

  import type { Tracker } from "../platform/backend.ts";
  import type { Journal } from "./journal.svelte.ts";

  let {
    journal,
    survey,
    questions = $bindable(),
    exclude,
  }: {
    journal: Journal;
    survey: boolean;
    questions: NonNullable<Tracker["after"]>;
    exclude: string;
  } = $props();
  const fields = $derived(
    journal.view?.series
      .map((s) => s.tracker)
      .filter((t) => t.kind !== "Timer" && t.tag !== exclude) ?? [],
  );
  const available = $derived(fields.filter((t) => !questions.some((q) => q.tag === t.tag)));
</script>

<fieldset class="grid min-w-0 gap-2">
  <legend class="mb-1 text-base font-bold">{survey ? "Survey fields" : "After stopping"}</legend>
  <p class="text-sm text-muted">Choose trackers to ask about. Each answer is optional.</p>
  {#each questions as question (question.tag)}
    {const field = $derived(fields.find((t) => t.tag === question.tag))}
    <div class="min-w-0 rounded-xl border border-line bg-card px-3 pb-3">
      <div class="flex items-center justify-between gap-2 text-sm">
        <label for={"prompt-" + question.tag} class="truncate">
          {field?.emoji}
          {field?.label} <span class="font-normal text-muted">#{question.tag}</span>
        </label>
        <button
          type="button"
          aria-label={"Remove question for " + question.tag}
          class="icon -mr-2"
          onclick={() => (questions = questions.filter((q) => q.tag !== question.tag))}
        >
          <X size={17} />
        </button>
      </div>
      <input
        id={"prompt-" + question.tag}
        aria-label={"Question for " + question.tag}
        class="w-full rounded-lg bg-canvas px-3 py-2 text-base"
        placeholder={field?.label}
        bind:value={question.prompt}
      />
    </div>
  {/each}
  {#if available.length}
    <select
      class="field"
      aria-label="Add follow-up tracker"
      onchange={(event) => {
        const select = event.currentTarget;
        if (select.value) questions.push({ tag: select.value, prompt: "" });
        select.value = "";
      }}
    >
      <option value="">＋ Add follow-up tracker</option>
      {#each available as t (t.tag)}
        <option value={t.tag}>{t.emoji} {t.label} · #{t.tag}</option>
      {/each}
    </select>
  {:else}
    <p class="text-sm text-muted">Add another non-timer tracker on Track to use it here.</p>
  {/if}
</fieldset>
