<script lang="ts">
  import Backup from "#lib/journal/Backup.svelte";
  import FollowUp from "#lib/journal/FollowUp.svelte";
  import LogForm from "#lib/journal/LogForm.svelte";
  import Modal from "#lib/journal/Modal.svelte";
  import TrackerForm from "#lib/journal/TrackerForm.svelte";

  import type { Journal } from "./journal.svelte.ts";
  import type { Panel } from "./panel.ts";
  let {
    journal,
    panel,
    close,
    complete,
    hide,
  }: { journal: Journal; panel: Panel; close: () => void; complete: () => void; hide: () => void } =
    $props();
</script>

{#if panel.kind === "backup"}
  <Modal
    title={journal.preview ? "Review import" : "Import backup"}
    locked={journal.busy}
    {close}
    error={journal.error}
  >
    <Backup {journal} {close} {complete} {hide} />
  </Modal>
{:else if panel.kind === "discard"}
  {const timer = $derived(panel.tracker)}
  <Modal title={"Discard " + timer.label + "?"} {close} error={journal.error}>
    <p>This stops the timer without logging any time. Closing this window keeps it running.</p>
    <div class="mt-5 flex flex-wrap justify-end gap-2">
      <button class="btn" onclick={close}>Keep running</button>
      <button
        class="btn bg-red-600 text-white"
        disabled={journal.busy}
        onclick={async () => {
          if (await journal.run({ type: "DiscardTimer", tag: timer.tag, started: timer.started }))
            close();
        }}
      >
        Discard timer
      </button>
    </div>
  </Modal>
{:else if panel.kind === "followup"}
  <Modal
    title={panel.tracker.emoji +
      " " +
      panel.tracker.label +
      (panel.tracker.kind === "Timer" ? " check-in" : "")}
    {close}
    error={journal.error}
  >
    <FollowUp {journal} owner={panel.tracker} id={panel.id} at={panel.at} {close} />
  </Modal>
{:else if panel.kind === "tracker"}
  <Modal title={panel.tracker ? "Edit tracker" : "Add tracker"} {close} error={journal.error}>
    <TrackerForm {journal} initial={panel.tracker} {close} />
  </Modal>
{:else if panel.kind === "log"}
  <Modal
    title={panel.tracker ? panel.tracker.emoji + " " + panel.tracker.label : "Edit entry"}
    {close}
    error={journal.error}
  >
    <LogForm {journal} tracker={panel.tracker} entry={panel.entry} at={panel.at} {close} />
  </Modal>
{/if}
