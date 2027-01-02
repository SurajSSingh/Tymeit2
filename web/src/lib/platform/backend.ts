import { Context, type Effect } from "effect";

// Generated from the Rust types.
import type { About, Action, JournalView } from "./web/wasm/app_wasm.js";

export type {
  Action,
  Entry,
  QuestionLink,
  Tracker,
  JournalView,
  Series,
} from "./web/wasm/app_wasm.js";

export type Progress = [message: string, done: number, total: number];

/** Your own application logic: `app-core`, in Rust. */
export class Backend extends Context.Service<
  Backend,
  {
    readonly preview: (
      saved: string,
      file: string,
      days: number[],
      progress: (update: Progress) => void,
      signal: AbortSignal,
    ) => Effect.Effect<JournalView>;
    readonly journal: (saved: string, action: Action, days: number[]) => Effect.Effect<JournalView>;
    readonly about: Effect.Effect<About>;
  }
>()("web/lib/platform/Backend") {}
