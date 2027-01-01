import { KeyValueStore } from "effect/persistence";

import { Backend, type Action, type JournalView } from "../platform/backend.ts";
import { getRuntime } from "../runtime.ts";

type Ready = Extract<JournalView, { status: "Ready" }>;
const key = "tymeit:journal:1";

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

export class Journal {
  private readonly runtime = getRuntime();
  private saved = "";
  view = $state.raw<Ready>();
  preview = $state.raw<Ready>();
  error = $state("");
  busy = $state(false);
  day = $state(today());
  days = $derived(week(this.day));
  version = $state("");

  async load() {
    const { version } = await this.runtime.runPromise(Backend.use((b) => b.about));
    this.version = version;
    await this.run({ type: "Open" });
  }

  private async commit(candidate: Ready) {
    const store = await this.runtime.runPromise(KeyValueStore.KeyValueStore);
    const current = await this.runtime.runPromise(store.get(key));
    if ((current ?? "") !== this.saved) {
      this.error =
        "Your journal changed in another window. Reload to see those changes before saving.";
      return false;
    }
    await this.runtime.runPromise(store.set(key, candidate.saved));
    this.saved = candidate.saved;
    this.view = candidate;
    this.preview = undefined;
    return true;
  }

  async run(action: Action, day = this.day) {
    if (this.busy) return false;
    this.busy = true;
    this.error = "";
    try {
      if (action.type === "LinkQuestions" && action.links.length === 0) {
        return this.preview ? await this.commit(this.preview) : false;
      }
      if (action.type === "Open") {
        const store = await this.runtime.runPromise(KeyValueStore.KeyValueStore);
        this.saved = (await this.runtime.runPromise(store.get(key))) ?? "";
      }
      const source = action.type === "LinkQuestions" ? this.preview?.saved : this.saved;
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
      if (
        action.type === "Open" ||
        (action.type === "SetupTimers" && result.report.surveys.length === 0)
      ) {
        this.day = day;
        this.view = result;
        return true;
      }
      return await this.commit(result);
    } catch {
      this.error = "Could not access the journal. Check that storage is available and try again.";
      return false;
    } finally {
      this.busy = false;
    }
  }
}
