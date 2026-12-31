<script lang="ts">
  import { FileUp } from "@lucide/svelte";
  import { onDestroy } from "svelte";

  import type { Journal } from "./journal.svelte.ts";
  let { journal, close, complete }: { journal: Journal; close: () => void; complete: () => void } =
    $props();
  let loading = $state(false);
  const controller = new AbortController();
  onDestroy(() => controller.abort());
  async function read(input: HTMLInputElement) {
    const file = input.files?.[0];
    if (!file) return;
    loading = true;
    try {
      const content = await file.text();
      if (!controller.signal.aborted) await journal.run({ type: "Import", file: content });
    } catch {
      journal.error = "Could not read this file.";
    } finally {
      input.value = "";
      loading = false;
    }
  }
</script>

<div class="grid gap-4 text-sm leading-relaxed">
  {#if journal.preview}
    {const { report, entries } = $derived(journal.preview)}
    <div class="grid grid-cols-2 gap-2">
      {#each [[report.added, "New entries"], [report.trackers, "New trackers"], [report.duplicates, "Already here"], [report.skipped, "Unreadable items"]] as item}
        <div class="rounded-xl bg-canvas p-3">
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
    {#if report.converted}<p>
        {report.converted} unsupported tracker types will become note trackers.
      </p>{/if}
    <p>
      Existing IDs and tracker tags take priority. Only notes, times and tracker settings are
      imported. Keep your original file.
    </p>
    <div class="flex justify-end gap-2">
      <button class="btn" onclick={close}>Cancel</button>
      <button
        class="btn primary"
        disabled={journal.busy || report.added + report.trackers === 0}
        onclick={async () => {
          if (await journal.run("confirm")) complete();
        }}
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
      <FileUp />{loading ? "Reading…" : "Choose JSON file"}
      <input
        aria-label="Choose JSON file"
        class="absolute inset-0 w-full cursor-pointer opacity-0"
        type="file"
        accept=".json,application/json"
        disabled={loading}
        onchange={(e) => void read(e.currentTarget)}
      />
    </label>
  {/if}
</div>
