import { Context, type Effect, type Layer } from "effect";
import type { HttpClient } from "effect/http";
import type { KeyValueStore } from "effect/persistence";

import type { Backend } from "./backend.ts";
import type { Notifications } from "./notifications.ts";

/** Offer an installed update. The current session chooses when to reload. */
export class Updates extends Context.Service<
  Updates,
  {
    readonly watch: (offer: (apply: () => void) => void, signal: AbortSignal) => void;
  }
>()("web/lib/platform/Updates") {}

/** Compare and replace a key in the same transaction. */
export class AtomicWrite extends Context.Service<
  AtomicWrite,
  {
    /** Paired stores can update or remove a second key in the same transaction. */
    readonly paired: boolean;
    readonly replace: (
      key: string,
      expected: string | undefined,
      value: string,
      pair?: { key: string; value: string | undefined },
    ) => Effect.Effect<boolean, KeyValueStore.KeyValueStoreError>;
  }
>()("web/lib/platform/AtomicWrite") {}

/**
 * Everything the app needs from its surroundings. `web/` and `tauri/` both implement all of it, so
 * the rest of the app never knows where it runs. To add a capability, add it here and follow the
 * type errors, then describe its behaviour in `contract.ts`.
 */
export type Platform =
  | Updates
  | AtomicWrite
  | Backend
  | HttpClient.HttpClient
  | KeyValueStore.KeyValueStore
  | Notifications;

export type PlatformLayer = Layer.Layer<Platform>;
