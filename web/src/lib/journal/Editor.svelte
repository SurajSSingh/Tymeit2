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
  }: { journal: Journal; panel: Panel; close: () => void; complete: () => void } = $props();
</script>

{#if panel.kind === "backup"}
  <Modal title={journal.preview ? "Review import" : "Import backup"} {close} error={journal.error}>
    <Backup {journal} {close} {complete} />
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
