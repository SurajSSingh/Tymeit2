import type { Entry, Tracker } from "../platform/backend.ts";
export type Panel =
  | { kind: "backup" }
  | { kind: "tracker"; tracker?: Tracker | undefined }
  | { kind: "log"; at: number; tracker?: Tracker; entry?: Entry };
