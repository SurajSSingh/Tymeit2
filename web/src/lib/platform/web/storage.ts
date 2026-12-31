import { Effect, Layer } from "effect";
import { KeyValueStore } from "effect/persistence";
import { clear, createStore, del, get, keys, set } from "idb-keyval";

const store = createStore("tymeit", "journal");
const run = <A>(method: string, operation: () => Promise<A>) =>
  Effect.tryPromise({
    try: operation,
    catch: () =>
      new KeyValueStore.KeyValueStoreError({ method, message: "Could not access local storage." }),
  });
const all = run("keys", () => keys<string>(store));

export const WebStorage = Layer.succeed(
  KeyValueStore.KeyValueStore,
  KeyValueStore.makeStringOnly({
    get: (key) => run("get", () => get<string>(key, store)),
    set: (key, value) => run("set", () => set(key, value, store)),
    remove: (key) => run("remove", () => del(key, store)),
    clear: run("clear", () => clear(store)),
    keys: all,
    size: all.pipe(Effect.map((list) => list.length)),
  }),
);
