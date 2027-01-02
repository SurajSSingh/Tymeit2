<script lang="ts">
  import { ArrowDown, ArrowUp, ListOrdered } from "@lucide/svelte";
  import { Schema } from "effect";
  import { KeyValueStore } from "effect/persistence";
  import { onMount } from "svelte";

  import { getRuntime } from "../runtime.ts";
  import Modal from "./Modal.svelte";

  let {
    boards,
    active,
    select,
  }: { boards: string[]; active: string; select: (name: string) => void } = $props();
  const runtime = getRuntime();
  const key = "tymeit:board-order";
  const decode = Schema.decodeSync(Schema.fromJsonString(Schema.Array(Schema.String)));
  let order = $state.raw<readonly string[]>([]);
  let editing = $state.raw<string[]>();
  let busy = $state(true);
  let error = $state("");
  const tabs = $derived([
    ...new Set([...order.filter((name) => boards.includes(name)), ...boards]),
  ]);

  async function load() {
    try {
      const value = await runtime.runPromise(
        KeyValueStore.KeyValueStore.use((store) => store.get(key)),
      );
      if (value !== undefined) order = decode(value);
    } catch {
      error = "Could not read the saved board order.";
    } finally {
      busy = false;
    }
  }
  onMount(() => {
    void load();
  });
  function move(index: number, offset: number) {
    if (!editing) return;
    const next = [...editing];
    const [name] = next.splice(index, 1);
    if (name) next.splice(index + offset, 0, name);
    editing = next;
  }
  async function save() {
    if (!editing || busy) return;
    busy = true;
    const next = editing;
    try {
      await runtime.runPromise(
        KeyValueStore.KeyValueStore.use((store) => store.set(key, JSON.stringify(next))),
      );
      order = next;
      editing = undefined;
      error = "";
    } catch {
      error = "Could not save the board order. Try again.";
    } finally {
      busy = false;
    }
  }
</script>

<div class="boards" role="group" aria-label="Boards">
  {#each ["", ...tabs] as board (board)}
    <button
      class="chip board"
      title={board || "All trackers"}
      aria-pressed={board === active}
      onclick={() => select(board)}
    >
      <span class="truncate">{board || "All"}</span>
    </button>
  {/each}
</div>
{#if tabs.length > 1}
  <button
    class="icon"
    aria-label="Reorder boards"
    title="Reorder boards"
    disabled={busy}
    onclick={() => (editing = [...tabs])}
  >
    <ListOrdered size={21} />
  </button>
{/if}
{#if editing}
  <Modal title="Reorder boards" close={() => (editing = undefined)} locked={busy} {error}>
    <p class="mb-3 text-sm text-muted">
      Move tabs up to show them first on this device. All stays first.
    </p>
    <ol class="grid gap-2">
      {#each editing as name, i (name)}
        <li class="flex items-center gap-2 rounded-xl bg-card px-3 py-1">
          <span class="min-w-0 flex-1 truncate font-semibold">{name}</span>
          <button
            class="icon disabled:opacity-30"
            aria-label={"Move " + name + " up"}
            disabled={busy || i === 0}
            onclick={() => move(i, -1)}
          >
            <ArrowUp size={19} />
          </button>
          <button
            class="icon disabled:opacity-30"
            aria-label={"Move " + name + " down"}
            disabled={busy || i === tabs.length - 1}
            onclick={() => move(i, 1)}
          >
            <ArrowDown size={19} />
          </button>
        </li>
      {/each}
    </ol>
    <button
      class="btn primary sticky bottom-0 mt-4 w-full"
      disabled={busy}
      onclick={() => void save()}
    >
      {busy ? "Saving…" : "Save order"}
    </button>
  </Modal>
{/if}
