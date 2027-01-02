<script lang="ts">
  import { FileUp } from "@lucide/svelte";

  import type { QuestionLink } from "../platform/backend.ts";
  import ImportDetails from "./ImportDetails.svelte";
  import ImportProgress from "./ImportProgress.svelte";
  import ImportTimers from "./ImportTimers.svelte";
  import type { Journal } from "./journal.svelte.ts";
  import SuggestedQuestions from "./SuggestedQuestions.svelte";
  let {
    journal,
    close,
    complete,
    hide,
  }: { journal: Journal; close: () => void; complete: () => void; hide: () => void } = $props();
  let selected = $state.raw<QuestionLink[]>([]);
  const progress = $derived(!journal.preview || journal.busy ? journal.job : undefined);
  const incoming = $derived(journal.preview?.report);
  let resume = $derived(incoming && !incoming.nomie ? [...incoming.running] : []);
  async function confirmImport(running: string[]) {
    const dismiss = running.filter((tag) => !resume.includes(tag));
    if (await journal.confirm({ type: "LinkQuestions", links: selected, dismiss })) complete();
  }
  function read(input: HTMLInputElement) {
    const file = input.files?.[0];
    if (file) void journal.prepare(file);
    input.value = "";
  }
</script>

<div class="grid gap-4 text-sm leading-relaxed">
  {#if progress}
    <ImportProgress {journal} {hide} {close} job={progress} />
  {:else if journal.preview}
    {const { report, entries } = $derived(journal.preview)}
    <div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
      {#each [[report.added, "New entries"], [report.trackers, "New trackers"], [report.duplicates, "Duplicate notes"], [report.skipped, "Unreadable items"]] as item}
        <div class="rounded-xl bg-card px-2 py-2 text-center text-xs">
          <strong class="block text-2xl">{item[0]}</strong>{item[1]}
        </div>
      {/each}
    </div>
    {#if entries.length}
      <p>
        After import, your journal will cover {new Date(
          entries.at(-1)?.at ?? 0,
        ).toLocaleDateString()} to {new Date(entries[0]?.at ?? 0).toLocaleDateString()}.
      </p>
    {/if}
    <ImportTimers preview={journal.preview} bind:resume />
    <SuggestedQuestions preview={journal.preview} bind:selected />
    {#if report.converted}<p>
        {report.converted} unsupported tracker types will become note trackers.
      </p>{/if}
    <ImportDetails {report} />
    {#if report.nomie}<p>
        Keep your original file. Attachments, contacts, goals, dashboards and plugins stay there.
      </p>{/if}
    <div class="sticky bottom-0 flex justify-end gap-2 bg-canvas py-1">
      <button class="btn" onclick={close}>Cancel</button>
      <button
        class="btn primary"
        disabled={journal.busy ||
          report.added +
            report.trackers +
            report.forms.length +
            report.defaults.length +
            selected.length ===
            0}
        onclick={() => confirmImport(report.running)}
      >
        Confirm import
      </button>
    </div>
  {:else}
    <p>
      In Nomie, open <strong>More → My Data → Backup Now</strong>. Choose that JSON file or a Tymeit
      backup to preview it here.
    </p>
    <p class="text-muted">
      Your data stays on this device. You’ll review the counts before saving.
    </p>
    <label class="btn primary relative cursor-pointer">
      <FileUp />Choose JSON file
      <input
        aria-label="Choose JSON file"
        class="absolute inset-0 w-full cursor-pointer opacity-0"
        type="file"
        accept=".json,application/json"
        onchange={(e) => void read(e.currentTarget)}
      />
    </label>
  {/if}
</div>
