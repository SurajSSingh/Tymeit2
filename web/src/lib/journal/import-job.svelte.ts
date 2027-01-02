import type { Ready } from "./snapshot.ts";

type State =
  | { kind: "preparing"; message: string; done: number; total: number }
  | { kind: "ready"; preview: Ready }
  | { kind: "stale" }
  | { kind: "failed"; message: string };

export class ImportJob {
  readonly started = Date.now();
  readonly controller = new AbortController();
  readonly file: File;
  state = $state.raw<State>({ kind: "preparing", message: "Reading file…", done: 0, total: 0 });
  constructor(file: File) {
    this.file = file;
  }
  get label() {
    switch (this.state.kind) {
      case "preparing": {
        const { message, done, total } = this.state;
        return total
          ? message + " · " + done.toLocaleString() + " of " + total.toLocaleString()
          : message;
      }
      case "ready":
        return "Import ready for review";
      case "stale":
        return "Journal changed · Refresh import";
      case "failed":
        return this.state.message;
    }
  }
  invalidate() {
    this.controller.abort();
    this.state = { kind: "stale" };
  }
}
