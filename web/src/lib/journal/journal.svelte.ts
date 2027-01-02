import { Effect } from "effect";

import { Backend, type Action } from "../platform/backend.ts";
import { AtomicWrite } from "../platform/platform.ts";
import { getRuntime } from "../runtime.ts";
import { fullSource, readJournal, snapshot, writeJournal, type Ready } from "./snapshot.ts";

export function localDate(at: number) {
  const d = new Date(at);
  return new Date(at - d.getTimezoneOffset() * 60000).toISOString().slice(0, 16);
}

function week(day: string) {
  return Array.from({ length: 8 }, (_, index) => {
    const d = new Date(day + "T00:00");
    return d.setDate(d.getDate() + index - 6);
  });
}

export const today = () => localDate(Date.now()).slice(0, 10);
export const time = (at: number) =>
  new Date(at).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
export function duration(seconds: number) {
  const s = Math.max(0, Math.floor(seconds));
  return [Math.floor(s / 3600), Math.floor(s / 60) % 60, s % 60]
    .map((v) => String(v).padStart(2, "0"))
    .join(":");
}

function display({ entries, series, spans, report }: Ready) {
  return { entries, series, spans, report };
}

export class Journal {
  private readonly runtime = getRuntime();
  private head: string | undefined;
  private cached: ReturnType<typeof snapshot>;
  private paired = false;
  view = $state.raw<
    Pick<Ready, "entries" | "series" | "spans" | "report"> & { recent?: Ready["entries"] }
  >();
  preview = $state.raw<Ready>();
  error = $state("");
  busy = $state(false);
  day = $state(today());
  days = $derived(week(this.day));
  version = $state("");

  async load() {
    const { version } = await this.runtime.runPromise(Backend.use((b) => b.about));
    this.paired = await this.runtime.runPromise(
      AtomicWrite.use((store) => Effect.succeed(store.paired)),
    );
    this.version = version;
    await this.run({ type: "Open" });
  }

  backup() {
    return this.exclusive(() => this.open(this.day));
  }

  private async commit(candidate: Ready, partial = false) {
    const previous = partial ? this.cached : undefined;
    const next = previous
      ? { ...previous, active: candidate.saved }
      : this.paired
        ? snapshot(candidate, this.days[0] ?? 0)
        : undefined;
    const written = await this.runtime.runPromise(writeJournal(this.head, candidate, next));
    if (written === undefined) {
      this.error =
        "Your journal changed in another window. Reload to see those changes before saving.";
      return false;
    }
    this.head = written;
    if (next) next.pending = false;
    this.cached = next;
    this.view = previous ? previous.join(candidate) : display(candidate);
    this.preview = undefined;
    return true;
  }

  private async open(day: string) {
    const stored = await this.runtime.runPromise(readJournal);
    if (stored.head === "" || (stored.head === undefined && this.head !== undefined)) {
      this.error = "The saved journal is missing or empty. Check storage before continuing.";
      return false;
    }
    const days = week(day);
    const result = await this.runtime.runPromise(
      Backend.use((b) => b.journal(stored.source, { type: "Open" }, days)),
    );
    if (result.status === "Error") {
      this.error = result.message;
      return false;
    }
    this.head = stored.head;
    this.cached = this.paired ? snapshot(result, days[0] ?? 0, stored) : undefined;
    this.day = day;
    this.view = display(result);
    return result.saved;
  }

  private source(action: Action, partial: boolean) {
    if (action.type === "LinkQuestions") return this.preview?.saved;
    return partial ? this.cached?.active : fullSource(this.head, this.cached);
  }

  private async exclusive<T>(operation: () => Promise<T>) {
    if (this.busy) return false;
    this.busy = true;
    this.error = "";
    try {
      return await operation();
    } catch {
      this.error = "Could not access the journal. Check that storage is available and try again.";
      return false;
    } finally {
      this.busy = false;
    }
  }

  run(action: Action, day = this.day) {
    return this.exclusive(async () => {
      if (
        action.type === "LinkQuestions" &&
        action.links.length === 0 &&
        (action.dismiss?.length ?? 0) === 0
      ) {
        return this.preview ? this.commit(this.preview) : false;
      }
      if (action.type === "Open") return Boolean(await this.open(day));
      const partial = this.cached?.allows(action) ?? false;
      const source = this.source(action, partial);
      if (source === undefined) return false;
      const result = await this.runtime.runPromise(
        Backend.use((b) => b.journal(source, action, week(day))),
      );
      if (result.status === "Error") {
        this.error = result.message;
        return false;
      }
      if (action.type === "Import") {
        this.preview = result;
        return true;
      }
      // A no-op setup leaves a fresh journal eligible for first import.
      if (action.type === "SetupTimers" && result.report.surveys.length === 0) return true;
      return this.commit(result, partial);
    });
  }
}
