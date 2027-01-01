<script lang="ts">
  import { Hash, AtSign, Plus, ArrowUp, PenLine } from "@lucide/svelte";
  let {
    text = $bindable(),
    add,
    busy,
    day,
  }: {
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
  function insert(prefix: string) {
    text += (text && !text.endsWith(" ") ? " " : "") + prefix;
    input?.focus();
  }
</script>

<div class="capture">
  <form
    class="note mx-auto flex max-w-3xl items-center rounded-full bg-input p-1 pl-4 focus-within:ring-2 focus-within:ring-primary"
    onsubmit={async (e) => {
      e.preventDefault();
      if (await add(text)) text = "";
    }}
  >
    {#if day}<span class="mr-2 text-xs font-bold text-primary">{day}</span>{/if}
    <input
      id="quick-note"
      bind:this={input}
      bind:value={text}
      aria-label="Quick note"
      class="min-w-0 flex-1 px-1 outline-none placeholder:text-muted sm:px-3"
      placeholder="What’s up?"
      required
    />
    {#if !text}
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
      <button class="send" aria-label="Save note" disabled={busy || !text.trim()}>
        <ArrowUp size={22} strokeWidth={2.5} />
      </button>
    </div>
  </form>
</div>
