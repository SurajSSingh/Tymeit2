import { Effect, Layer } from "effect";
import { KeyValueStore } from "effect/persistence";
import { clear, createStore, del, get, keys, set, promisifyRequest } from "idb-keyval";

import { AtomicWrite } from "../platform.ts";

const run = <A>(method: string, operation: () => Promise<A>) =>
  Effect.tryPromise({
    try: operation,
    catch: () =>
      new KeyValueStore.KeyValueStoreError({ method, message: "Could not access local storage." }),
  });
export function webStorage(database: string) {
  const store = createStore(database, "journal");
  const all = run("keys", () => keys<string>(store));

  return Layer.merge(
    Layer.succeed(AtomicWrite, {
      paired: true,
      replace: (key, expected, value, pair) =>
        run("replace", () =>
          store("readwrite", (bucket) => {
            let matched = false;
            const request = bucket.get(key);
            request.onsuccess = () => {
              if (request.result === expected) {
                bucket.put(value, key);
                if (pair) {
                  if (pair.value === undefined) bucket.delete(pair.key);
                  else bucket.put(pair.value, pair.key);
                }
                matched = true;
              }
            };
            return promisifyRequest(bucket.transaction).then(() => matched);
          }),
        ),
    }),
    Layer.succeed(
      KeyValueStore.KeyValueStore,
      KeyValueStore.makeStringOnly({
        get: (key) => run("get", () => get<string>(key, store)),
        set: (key, value) => run("set", () => set(key, value, store)),
        remove: (key) => run("remove", () => del(key, store)),
        clear: run("clear", () => clear(store)),
        keys: all,
        size: all.pipe(Effect.map((list) => list.length)),
      }),
    ),
  );
}
