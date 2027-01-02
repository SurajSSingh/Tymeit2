import type { Entry, Tracker } from "../platform/backend.ts";
export type Panel =
  | { kind: "backup" }
  | { kind: "discard"; tracker: Tracker }
  | { kind: "followup"; tracker: Tracker; id: string; at: number }
  | { kind: "tracker"; tracker?: Tracker | undefined }
  | { kind: "log"; at: number; tracker?: Tracker; entry?: Entry };
