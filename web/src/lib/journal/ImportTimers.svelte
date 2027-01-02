<script lang="ts">
  import type { JournalView } from "../platform/backend.ts";
  let {
    preview,
    resume = $bindable(),
  }: { preview: Extract<JournalView, { status: "Ready" }>; resume: string[] } = $props();
  const report = $derived(preview.report);
  const surveys = $derived.by(() => {
    return preview.series
      .filter(
        (s) =>
          preview.report.surveys.includes(s.tracker.tag) || report.forms.includes(s.tracker.tag),
      )
      .map(({ tracker }) => ({
        label: (tracker.kind === "Note" ? "Survey · " : "After stopping ") + tracker.label,
        fields: tracker.after?.map((q) => "#" + q.tag).join(" "),
      }));
  });
</script>

{#each preview.series.filter( (s) => report.defaults.includes(s.tracker.tag) ) as { tracker } (tracker.tag)}
  <p>Restore default for {tracker.label} · {tracker.preset}</p>
{/each}
{#if report.running.length}
  <fieldset class="grid gap-2 rounded-xl bg-soft p-3">
    <legend class="sr-only">Running timers</legend>
    <h3 class="font-bold">Resume running timers?</h3>
    <p>
      Selected timers include all time since the start shown. Leave unchecked to import the tracker
      stopped without logging that gap.
    </p>
    {#each preview.series.filter( (s) => report.running.includes(s.tracker.tag) ) as { tracker } (tracker.tag)}
      <label class="flex items-center gap-3 wrap-anywhere">
        <input
          type="checkbox"
          class="size-5 shrink-0 accent-primary"
          bind:group={resume}
          value={tracker.tag}
        />
        <span>
          Resume {tracker.label} <br /><span class="text-xs text-muted">
            Started {new Date(tracker.started).toLocaleString()}
          </span>
        </span>
      </label>
    {/each}
  </fieldset>
{/if}
{#each surveys as survey}
  <p class="rounded-xl bg-soft p-3 wrap-anywhere">
    <strong>{survey.label}</strong> · {survey.fields}
  </p>
{/each}
