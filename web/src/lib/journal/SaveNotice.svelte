<script lang="ts">
  import type { Entry } from "../platform/backend.ts";
  import type { Journal } from "./journal.svelte.ts";
  import Modal from "./Modal.svelte";

  let {
    notice,
    journal,
    stop,
    dismiss,
  }: { notice: string; journal: Journal; stop: Entry | undefined; dismiss: () => void } = $props();
  let confirming = $state.raw<Entry>();
  async function discard() {
    if (!confirming) return;
    const current = journal.recentEntry(confirming.id);
    if (current?.text !== confirming.text || current.at !== confirming.at) {
      journal.error = "The saved session changed. Check the timeline.";
      return;
    }
    if (await journal.run({ type: "Delete", id: confirming.id })) confirming = undefined;
  }
</script>

{#if notice}
  <p
    role="status"
    class="pointer-events-none fixed bottom-36 left-1/2 z-20 flex w-max max-w-[95vw] -translate-x-1/2 items-center gap-3 rounded-full bg-ink px-5 py-3 text-sm font-medium text-card shadow-lg lg:bottom-24"
  >
    <span class="truncate">{notice}</span>
    {#if stop}
      <button
        class="pointer-events-auto font-bold underline"
        aria-label="Discard saved session"
        disabled={journal.busy}
        onclick={() => {
          confirming = stop;
          dismiss();
        }}
      >
        Discard
      </button>
    {/if}
  </p>
{/if}
{#if confirming}
  <Modal
    title="Discard saved session?"
    error={journal.error}
    locked={journal.busy}
    close={() => (confirming = undefined)}
  >
    <p class="wrap-anywhere">{confirming.text}</p>
    <div class="mt-4 flex flex-wrap justify-end gap-2">
      <button class="btn" disabled={journal.busy} onclick={() => (confirming = undefined)}>
        Keep session
      </button>
      <button
        class="btn bg-red-600 text-white"
        disabled={journal.busy}
        onclick={() => void discard()}
      >
        Confirm discard
      </button>
    </div>
  </Modal>
{/if}
