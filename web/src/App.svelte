<script lang="ts">
  import { FileUp, Download } from "@lucide/svelte";
  import { onMount } from "svelte";

  import Board from "#lib/journal/Board.svelte";
  import Composer from "#lib/journal/Composer.svelte";
  import DayHeading from "#lib/journal/DayHeading.svelte";
  import Editor from "#lib/journal/Editor.svelte";
  import ImportNotice from "#lib/journal/ImportNotice.svelte";
  import { Journal, localDate, today } from "#lib/journal/journal.svelte.ts";
  import Navigation, { type Tab } from "#lib/journal/Navigation.svelte";
  import type { Panel } from "#lib/journal/panel.ts";
  import SaveNotice from "#lib/journal/SaveNotice.svelte";
  import Stats from "#lib/journal/Stats.svelte";
  import Timeline from "#lib/journal/Timeline.svelte";
  import UpdateNotice from "#lib/journal/UpdateNotice.svelte";
  import type { Entry, Tracker } from "#lib/platform/backend.ts";

  const journal = new Journal();
  let tab = $state<Tab>("Track");
  let panel = $state.raw<Panel>();
  let text = $state("");
  let now = $state(Date.now());
  let date = $state(today());
  const version = $derived(journal.view && "Version " + journal.version);
  const canCompose = $derived((tab === "Track" || tab === "Timeline") && journal.view);
  const current = $derived(journal.day === date);
  const noteDay = $derived(current ? "" : journal.day);
  const updateBusy = $derived(journal.busy || Boolean(panel || journal.job) || !journal.view);
  const error = $derived(!panel && journal.error);
  let notice = $state("");
  let stopped = $state.raw<Entry>();
  let timeout: ReturnType<typeof setTimeout>;
  function notify(message: string, stop?: Entry) {
    stopped = stop;
    notice = message;
    clearTimeout(timeout);
    timeout = setTimeout(() => (notice = ""), stop ? 8000 : 2200);
  }
  onMount(() => {
    void journal.load().catch(() => {
      journal.error = "Could not start the journal. Please reload.";
    });
    const clock = setInterval(() => {
      now = Date.now();
      if (date !== today() && !panel && !journal.busy) {
        if (current) void changeDate(today());
        date = today();
      }
    }, 1000);
    return () => {
      journal.cancelImport();
      clearInterval(clock);
      clearTimeout(timeout);
    };
  });
  async function changeDate(value: string) {
    if (value && value <= today()) await journal.run({ type: "Open" }, value);
  }
  function stamp() {
    return current
      ? Date.now()
      : new Date(journal.day + "T" + localDate(Date.now()).slice(11)).getTime();
  }
  function close() {
    if (panel?.kind === "backup") journal.cancelImport();
    panel = undefined;
    journal.error = "";
  }
  async function add(note: string) {
    if (
      await journal.run({ type: "Add", id: crypto.randomUUID(), at: stamp(), text: note.trim() })
    ) {
      notify("Entry saved");
      return true;
    }
    return false;
  }
  async function log(t: Tracker) {
    if (t.kind === "Note" && t.after?.length) {
      panel = { kind: "followup", tracker: t, id: crypto.randomUUID(), at: stamp() };
      return;
    }
    if (t.kind === "Count") {
      await add("#" + t.tag);
      return;
    }
    if (t.kind === "Timer" && current) return toggleTimer(t);
    panel = { kind: "log", tracker: t, at: stamp() };
  }
  async function toggleTimer(t: Tracker) {
    const id = crypto.randomUUID();
    const at = Date.now();
    if (!(await journal.run({ type: "Timer", tag: t.tag, id, at }))) return;
    if (journal.view?.report.questions.length) {
      notice = "";
      panel = { kind: "followup", tracker: t, id, at };
    } else {
      const stop = t.started ? journal.recentEntry(id) : undefined;
      notify(t.label + (t.started ? " saved" : " started"), stop);
    }
  }
  function editTracker(t?: Tracker) {
    panel = t?.started ? { kind: "discard", tracker: t } : { kind: "tracker", tracker: t };
  }
  function edit(entry: Entry) {
    panel = { kind: "log", entry, at: entry.at };
  }
  async function setupTimers() {
    if (await journal.run({ type: "SetupTimers" })) {
      const tags = journal.view?.report.surveys ?? [];
      notify(
        tags.length > 0
          ? "Added questions for " + tags.map((tag) => "#" + tag).join(", ")
          : "No new questions to add",
      );
    }
  }
  async function backup() {
    const saved = await journal.backup();
    if (!saved) return;
    const url = URL.createObjectURL(new Blob([saved], { type: "application/json" }));
    const link = document.createElement("a");
    link.href = url;
    link.download = "tymeit-" + today() + ".json";
    link.click();
    setTimeout(() => URL.revokeObjectURL(url), 30000);
  }
</script>

<div class="journal">
  <Navigation bind:tab>{@render importButton()}</Navigation>
  {#snippet importButton()}
    <button
      class="import flex items-center gap-2 rounded-xl p-2.5 text-sm font-semibold text-primary hover:bg-soft"
      aria-label="Import Nomie"
      title="Import Nomie"
      disabled={!journal.view}
      onclick={() => (panel = { kind: "backup" })}
    >
      <FileUp size={21} /><span class="hidden lg:inline">Import Nomie</span>
    </button>
  {/snippet}
  <div class="flex min-w-0 flex-col">
    <ImportNotice {journal} hidden={Boolean(panel)} show={() => (panel = { kind: "backup" })} />
    <UpdateNotice busy={updateBusy} draft={Boolean(text || journal.draft)} more={tab === "More"} />
    {#key tab}
      <main class="min-h-0 flex-1 overflow-y-auto">
        <div class="shell">
          {#if tab !== "Track"}
            <div class="flex items-center justify-between gap-2 py-3">
              <DayHeading {journal} {tab} {date} {current} {changeDate} />
              <div class="lg:hidden">{@render importButton()}</div>
            </div>
          {/if}
          {#if error}<p role="alert" class="mb-4 text-red-600">
              {error}
            </p>{/if}
          {#if !journal.view}
            <p class="p-6 text-center text-muted" role="status" hidden={Boolean(error)}>
              Opening journal…
            </p>
          {:else if tab === "Track"}
            <Board {journal} {now} {current} edit={editTracker} log={(t) => void log(t)}>
              {#snippet dateControls()}
                <DayHeading {journal} {tab} {date} {current} {changeDate} />
              {/snippet}
              {#snippet mobileImport()}
                <div class="lg:hidden">{@render importButton()}</div>
              {/snippet}
            </Board>
            <Timeline {journal} {edit} compact />
          {:else if tab === "Timeline"}<Timeline {journal} {edit} />
          {:else if tab === "Stats"}<Stats {journal} />
          {:else}
            <section class="panel grid gap-4 p-6">
              <h3 class="text-xl font-bold">My data</h3>
              <p>{journal.view.entries.length} entries · {journal.view.series.length} trackers</p>
              <p class="max-w-xl text-muted">
                Your journal lives on this device. Export it regularly and before clearing site
                data. Backup files contain your notes in plain text.
              </p>
              <div class="flex flex-wrap gap-3">
                <button class="btn primary" disabled={journal.busy} onclick={backup}>
                  <Download />Export Tymeit JSON
                </button>
                <button class="btn new" onclick={() => (panel = { kind: "backup" })}>
                  <FileUp />Import backup
                </button>
              </div>
            </section>
            <section class="panel mt-4 grid gap-3 p-6">
              <h3 class="text-xl font-bold">Timer questions</h3>
              <p class="max-w-xl">
                Add Sleep, Exercise and Eating with questions about rest, activity and food. This
                adds missing trackers and skips running timers, incompatible tags and timers that
                already have questions.
              </p>
              <button
                class="btn new justify-self-start"
                disabled={journal.busy}
                onclick={() => void setupTimers()}
              >
                Add starter questions
              </button>
            </section>
            <section class="panel mt-4 grid gap-3 p-6">
              <h3 class="text-xl font-bold">Quick notes</h3>
              <p>
                Write <strong>Lunch #water(2) @sam +work</strong> to log two glasses and remember the
                person and context. Search any of these in Timeline.
              </p>
              <p>
                Tap a timer to start or stop it. Open its ⋮ menu and choose “After stopping” to add
                questions. Create any trackers you need first. Skipping keeps the time. Select an
                earlier day to fill in a missed entry.
              </p>
            </section>
          {/if}
          <p class="mt-5 text-center text-xs text-muted">{version}</p>
        </div>
      </main>
    {/key}
    {#if canCompose}
      <Composer {journal} {add} bind:text busy={journal.busy} day={noteDay} />
    {/if}
  </div>
</div>
<SaveNotice {notice} {journal} stop={stopped} dismiss={() => (notice = "")} />
{#if panel}<Editor
    {panel}
    hide={() => (panel = undefined)}
    {journal}
    {close}
    complete={() => {
      close();
      notify("Import complete");
    }}
  />{/if}
