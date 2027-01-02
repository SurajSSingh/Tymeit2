<script lang="ts">
  import { Hash, AtSign, Plus, ArrowUp, PenLine } from "@lucide/svelte";

  import { time, type Journal } from "./journal.svelte.ts";
  let {
    journal,
    text = $bindable(),
    add,
    busy,
    day,
  }: {
    journal: Journal;
    text: string;
    add: (note: string) => Promise<boolean>;
    busy: boolean;
    day: string;
  } = $props();
  const shortcuts = [
    ["#", Hash, "Tracker"],
    ["@", AtSign, "Person"],
    ["+", Plus, "Context"],
  ] as const;
  let input = $state<HTMLInputElement>();
  const content = $derived(journal.draft?.text ?? text);
  function change(value: string) {
    if (journal.draft) journal.draft.text = value;
    else text = value;
  }
  $effect(() => {
    if (journal.draft && input) {
      input.focus();
      input.setSelectionRange(input.value.length, input.value.length);
    }
  });
  function insert(prefix: string) {
    change(content + (content && !content.endsWith(" ") ? " " : "") + prefix);
    input?.focus();
  }
</script>

<div class="capture">
  {#if journal.draft}
    <div
      class="mx-auto flex max-w-3xl items-center justify-between px-3 pb-1 text-sm font-semibold"
    >
      Editing timer · {time(journal.draft.stop.at)}
      <button class="p-2 text-primary" disabled={busy} onclick={() => (journal.draft = undefined)}>
        Discard edits
      </button>
    </div>
  {/if}
  <form
    class="note mx-auto flex max-w-3xl items-center rounded-full bg-input p-1 pl-4 focus-within:ring-2 focus-within:ring-primary"
    onsubmit={async (e) => {
      e.preventDefault();
      if (journal.draft) await journal.saveDraft();
      else if (await add(text)) text = "";
    }}
  >
    {#if day && !journal.draft}<span class="mr-2 text-xs font-bold text-primary">{day}</span>{/if}
    <input
      id="quick-note"
      bind:this={input}
      bind:value={() => content, change}
      aria-label="Quick note"
      class="min-w-0 flex-1 px-1 outline-none placeholder:text-muted sm:px-3"
      placeholder="What’s up?"
      required
    />
    {#if !content}
      <label class="write" for="quick-note"><PenLine size={18} /></label>
    {/if}
    <div class="shortcuts flex items-center">
      {#each shortcuts as [prefix, Icon, name]}
        <button
          type="button"
          class="icon"
          aria-label={name}
          title={name}
          onclick={() => insert(prefix)}
        >
          <Icon size={19} />
        </button>
      {/each}
      <button class="send" aria-label="Save note" disabled={busy || !content.trim()}>
        <ArrowUp size={22} strokeWidth={2.5} />
      </button>
    </div>
  </form>
</div>
