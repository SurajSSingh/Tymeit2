import { Effect } from "effect";
import { KeyValueStore } from "effect/persistence";

import type { Action, JournalView } from "../platform/backend.ts";
import { AtomicWrite } from "../platform/platform.ts";

export type Ready = Extract<JournalView, { status: "Ready" }>;
const key = "tymeit:journal:1";
const pastKey = key + ":history";
const marker = "tymeit-window:";
const separator = "\n--history--\n";

export const readJournal = Effect.gen(function* () {
  const store = yield* KeyValueStore.KeyValueStore;
  const head = yield* store.get(key);
  if (head === undefined || !head.startsWith(marker))
    return { head, source: head ?? "", prefix: "", past: "" };
  const prefix = head.slice(0, head.indexOf("\n") + 1);
  const history = yield* store.get(pastKey);
  if (!prefix || history === undefined || !history.startsWith(prefix)) {
    throw new Error("Missing or stale journal history");
  }
  const past = history.slice(prefix.length);
  return { head, source: head.slice(prefix.length) + separator + past, prefix, past };
});

type Stored = Effect.Success<typeof readJournal>;

// Keep old notes available for searching and editing, outside routine backend calls.
export function snapshot(view: Ready, start: number, stored?: Stored) {
  if (!view.active) return undefined;
  const entries = view.entries.slice(view.entries.findIndex((entry) => entry.at < start));
  const spans = view.spans.filter((span) => span.end < start);
  const ids = new Set(entries.map((entry) => entry.id));
  const reuse = stored?.past === view.history;
  const prefix = reuse ? stored.prefix : marker + crypto.randomUUID() + "\n";
  return {
    prefix,
    history: view.history,
    active: view.active,
    pending: !reuse,
    allows(action: Action) {
      if (action.type === "DiscardTimer") return true;
      if (action.type === "Answer" || action.type === "Delete") return !ids.has(action.id);
      return (
        (action.type === "Timer" ||
          action.type === "Add" ||
          action.type === "Edit" ||
          action.type === "Survey") &&
        action.at >= start &&
        !ids.has(action.id)
      );
    },
    join(result: Ready) {
      // Only Timeline, More and the interval editor need the entire list.
      let allEntries: Ready["entries"] | undefined;
      let allSpans: Ready["spans"] | undefined;
      return {
        series: result.series,
        report: result.report,
        recent: result.entries,
        get entries() {
          return (allEntries ??= result.entries.concat(entries));
        },
        get spans() {
          return (allSpans ??= result.spans.concat(spans));
        },
      };
    },
  };
}

type Snapshot = ReturnType<typeof snapshot>;

export function fullSource(head: string | undefined, cached: Snapshot) {
  return cached ? cached.active + separator + cached.history : (head ?? "");
}

export function writeJournal(expected: string | undefined, view: Ready, cached: Snapshot) {
  return AtomicWrite.use((store) => {
    const next = store.paired ? cached : undefined;
    const head = next ? next.prefix + next.active : view.saved;
    const pair =
      next?.pending === true
        ? { key: pastKey, value: next.prefix + next.history }
        : !next && expected?.startsWith(marker) === true
          ? { key: pastKey, value: undefined }
          : undefined;
    return store
      .replace(key, expected, head, pair)
      .pipe(Effect.map((ok) => (ok ? head : undefined)));
  });
}
