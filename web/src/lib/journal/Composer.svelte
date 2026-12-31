<script lang="ts">
  import { Hash, AtSign, Plus, ArrowUp, PenLine } from "@lucide/svelte";
  let {
    text = $bindable(),
    add,
    busy,
  }: { text: string; add: (note: string) => Promise<boolean>; busy: boolean } = $props();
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

<form
  class="panel mb-7 flex items-center gap-0.5 p-2.5 pl-4 sm:gap-1 sm:pl-5"
  onsubmit={async (e) => {
    e.preventDefault();
    if (await add(text)) text = "";
  }}
>
  <PenLine size={20} class="hidden text-muted sm:block" />
  <input
    bind:this={input}
    bind:value={text}
    aria-label="Quick note"
    class="min-w-0 flex-1 px-1 outline-none placeholder:text-muted sm:px-3"
    placeholder="What’s up?"
    required
  />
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
</form>
