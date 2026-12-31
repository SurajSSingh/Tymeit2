<script lang="ts">
  import { LayoutGrid, History, ChartColumn, Ellipsis, FileUp, Download } from "@lucide/svelte";
  import { onMount } from "svelte";

  import Board from "#lib/journal/Board.svelte";
  import Composer from "#lib/journal/Composer.svelte";
  import DayHeading from "#lib/journal/DayHeading.svelte";
  import Editor from "#lib/journal/Editor.svelte";
  import { Journal, localDate, today } from "#lib/journal/journal.svelte.ts";
  import type { Panel } from "#lib/journal/panel.ts";
  import Stats from "#lib/journal/Stats.svelte";
  import Timeline from "#lib/journal/Timeline.svelte";
  import type { Entry, Tracker } from "#lib/platform/backend.ts";

  const tabs = [
    ["Track", LayoutGrid],
    ["Timeline", History],
    ["Stats", ChartColumn],
    ["More", Ellipsis],
  ] as const;
  type Tab = (typeof tabs)[number][0];
  const journal = new Journal();
  let tab = $state<Tab>("Track");
  let panel = $state.raw<Panel>();
  let text = $state("");
  let now = $state(Date.now());
  let date = $state(today());
  const current = $derived(journal.day === date);
  let notice = $state("");
  let timeout: ReturnType<typeof setTimeout>;
  function notify(message: string) {
    notice = message;
    clearTimeout(timeout);
    timeout = setTimeout(() => (notice = ""), 2200);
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
    panel = undefined;
    journal.preview = undefined;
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
    if (t.kind === "Count") {
      await add("#" + t.tag);
      return;
    }
    if (t.kind === "Timer" && current) {
      if (
        await journal.run({ type: "Timer", tag: t.tag, id: crypto.randomUUID(), at: Date.now() })
      ) {
        notify(t.label + (t.started ? " saved" : " started"));
      }
      return;
    }
    panel = { kind: "log", tracker: t, at: stamp() };
  }
  function edit(entry: Entry) {
    panel = { kind: "log", entry, at: entry.at };
  }
  function backup() {
    const url = URL.createObjectURL(
      new Blob([journal.view?.saved ?? ""], { type: "application/json" }),
    );
    const link = document.createElement("a");
    link.href = url;
    link.download = "tymeit-" + today() + ".json";
    link.click();
    setTimeout(() => URL.revokeObjectURL(url), 30000);
  }
</script>

<header class="border-b border-line bg-card">
  <div class="shell flex h-[68px] items-center justify-between sm:h-[76px]">
    <h1 class="flex items-center gap-2.5 text-2xl font-extrabold tracking-[-0.045em]">
      <img src={import.meta.env.BASE_URL + "icons/icon.svg"} width="36" height="36" alt="" />Tymeit
    </h1>
    <nav aria-label="Main" class="flex">
      {#each tabs as [name, Icon] (name)}
        <button aria-current={tab === name ? "page" : undefined} onclick={() => (tab = name)}>
          <Icon size={19} strokeWidth={2.1} />{name}
        </button>
      {/each}
    </nav>
    <button
      class="btn import"
      disabled={!journal.view}
      onclick={() => (panel = { kind: "backup" })}
    >
      <FileUp />Import<span class="hidden md:inline">Nomie</span>
    </button>
  </div>
</header>
<main class="shell pt-6 pb-28 sm:pt-9 sm:pb-12">
  <DayHeading {journal} {tab} {date} {current} {changeDate} />
  {#if journal.error && !panel}<p role="alert" class="mb-4 text-red-600">{journal.error}</p>{/if}
  {#if journal.view}
    {#if tab === "Track"}
      <Composer {add} bind:text busy={journal.busy} />
      <Board
        {journal}
        {now}
        {current}
        edit={(t) => (panel = { kind: "tracker", tracker: t })}
        log={(t) => void log(t)}
      />
      <Timeline {journal} {edit} compact />
    {:else if tab === "Timeline"}<Timeline {journal} {edit} />
    {:else if tab === "Stats"}<Stats {journal} />
    {:else}
      <section class="panel grid gap-4 p-6">
        <h3 class="text-xl font-bold">My data</h3>
        <p>{journal.view.entries.length} entries · {journal.view.series.length} trackers</p>
        <p class="max-w-xl text-muted">
          Your journal lives on this device. Export it regularly and before clearing site data.
          Backup files contain your notes in plain text.
        </p>
        <div class="flex flex-wrap gap-3">
          <button class="btn primary" onclick={backup}><Download />Export Tymeit JSON</button>
          <button class="btn new" onclick={() => (panel = { kind: "backup" })}>
            <FileUp />Import backup
          </button>
        </div>
      </section>
      <section class="panel mt-4 grid gap-3 p-6">
        <h3 class="text-xl font-bold">Quick notes</h3>
        <p>
          Write <strong>Lunch #water(2) @sam +work</strong> to log two glasses and remember the person
          and context. Search any of these in Timeline.
        </p>
        <p>
          Tap a timer to start or stop it. Durations are saved in seconds. Select an earlier day to
          fill in a missed entry.
        </p>
      </section>
    {/if}
    <p class="mt-6 text-center text-xs text-muted">Version {journal.version}</p>
  {/if}
</main>
{#if notice}<p
    role="status"
    class="fixed bottom-24 left-1/2 z-20 -translate-x-1/2 rounded-full bg-ink px-5 py-3 text-sm font-medium text-card shadow-lg sm:bottom-6"
  >
    {notice}
  </p>{/if}
{#if panel}<Editor
    {panel}
    {journal}
    {close}
    complete={() => {
      close();
      notify("Import complete");
    }}
  />{/if}
