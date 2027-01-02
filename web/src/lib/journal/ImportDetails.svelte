<script lang="ts">
  import type { JournalView } from "../platform/backend.ts";

  let { report }: { report: Extract<JournalView, { status: "Ready" }>["report"] } = $props();

  // Explicit allowlist. Never include names, notes, identifiers, dates or coordinates.
  const counts = $derived(
    JSON.stringify(
      {
        entriesAdded: report.added,
        duplicateEntries: report.duplicates,
        distinctVariantsKept: report.variants,
        localEditsKept: report.conflicts,
        trackersAdded: report.trackers,
        trackersKept: report.retained.length,
        trackerTypesConverted: report.converted,
        skippedItems: report.skipped,
        undated: report.undated,
        empty: report.empty,
        uncountedValues: report.unparsed,
        surveyDefaults: report.placeholders,
        locationRecords: report.locations,
        runningTimers: report.running.length,
      },
      null,
      2,
    ),
  );
  const hasDetails = $derived(
    [
      report.skipped,
      report.variants,
      report.conflicts,
      report.retained.length,
      report.unparsed,
      report.placeholders,
      report.locations,
    ].some((n) => n > 0),
  );
</script>

{#if hasDetails}
  <section class="grid gap-2 rounded-xl bg-soft p-3 wrap-anywhere">
    <h3 class="font-bold">Migration details</h3>
    {#if report.skipped}
      <p>
        Skipped {report.skipped} items. {report.undated} had no usable date and {report.empty} had no
        note or location. Other skips are unreadable books or trackers.
      </p>
    {/if}
    {#if report.variants}<p>Kept {report.variants} additional entries with reused IDs.</p>{/if}
    {#if report.conflicts}<p>
        Kept your local version of {report.conflicts} entries that differ from the backup.
      </p>{/if}
    {#if report.retained.length}
      <details>
        <summary class="cursor-pointer font-semibold">
          Keeping {report.retained.length} local trackers
        </summary>
        <p>
          Local settings, questions and timer starts take priority for {report.retained
            .map((tag) => "#" + tag)
            .join(", ")}.
        </p>
      </details>
    {/if}
    {#if report.unparsed}<p>
        {report.unparsed} values have no matching tracker or supported format. They stay in the notes
        and are excluded from totals.
      </p>{/if}
    {#if report.placeholders}<p>
        Excluded {report.placeholders} likely one-second survey defaults from timer totals. The original
        notes stay intact.
      </p>{/if}
    {#if report.locations}<p>
        {report.locations} records contain location data. Tymeit saves coordinates in plain text with
        your journal and exports.
      </p>{/if}
  </section>
{/if}
<details>
  <summary class="cursor-pointer font-semibold text-primary">Shareable counts only</summary>
  <p class="my-2 text-muted">
    Copy these counts for troubleshooting. They contain no journal text, tracker names, dates or
    coordinates.
  </p>
  <textarea
    class="field font-mono text-xs"
    readonly
    aria-label="Migration counts"
    rows="7"
    value={counts}
    onclick={(event) => event.currentTarget.select()}></textarea>
</details>
