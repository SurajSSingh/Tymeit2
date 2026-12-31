import { Arbitrary, Effect, Equal, Schema } from "effect";
import { HttpClient } from "effect/http";
import { KeyValueStore } from "effect/persistence";

import { Backend } from "./backend.ts";
import { Notifications } from "./notifications.ts";
import type { Platform } from "./platform.ts";

class Mismatch extends Schema.TaggedError<Mismatch, { readonly brand: unique symbol }>()(
  "Mismatch",
  {
    actual: Schema.Unknown,
    expected: Schema.Unknown,
  },
) {}

const expectEqual = (actual: unknown, expected: unknown) =>
  Equal.equals(actual, expected) ? Effect.void : Effect.fail(new Mismatch({ actual, expected }));

type Check = Effect.Effect<void, unknown, Platform>;

const saysItsVersion: Check = Effect.gen(function* () {
  const { version } = yield* Backend.use((backend) => backend.about);
  yield* expectEqual(/^\d+\.\d+\.\d+/u.test(version), true);
});

const journal: Check = Effect.gen(function* () {
  const result = yield* Backend.use((backend) =>
    backend.journal(
      "",
      { type: "Add", id: "test", at: 123, text: "Lunch #water(2) @sam" },
      [100, 200],
    ),
  );
  yield* expectEqual(
    result.status === "Ready" && result.series.find((s) => s.tracker.tag === "water")?.days[0],
    2,
  );
});

const stores: Check = Effect.gen(function* () {
  const store = KeyValueStore.prefix(yield* KeyValueStore.KeyValueStore, "contract:");
  yield* store.clear;
  yield* expectEqual(yield* store.get("a"), undefined);
  yield* store.remove("a");

  yield* store.set("a", "1");
  yield* store.set("a", 'ünï\n"quoted"');
  yield* store.set("b", "2");
  yield* expectEqual(yield* store.get("a"), 'ünï\n"quoted"');
  yield* expectEqual((yield* store.keys).toSorted(), ["a", "b"]);

  yield* store.clear;
  yield* expectEqual(yield* store.size, 0);
});

// Half of an emoji, as in `"👋".slice(0, 1)`, is text in JavaScript but not in Rust. Storing it
// crashed the desktop app, while browsers replace it with "�".
const storesAnyText: Check = Effect.gen(function* () {
  const store = KeyValueStore.prefix(yield* KeyValueStore.KeyValueStore, "contract:");
  const isStored = Effect.fn("contract.isStored")(function* (text: string) {
    yield* store.set(text, text);
    const stored = yield* store.get(text);
    return stored?.toWellFormed() === text.toWellFormed();
  });
  yield* expectEqual(yield* isStored("a\uD83D"), true);
  const result = yield* Arbitrary.checkEffect(Arbitrary.schema(Schema.String), isStored);
  yield* expectEqual(Arbitrary.formatCheckFailure(result), undefined);
  yield* store.clear;
});

const fetches: Check = Effect.gen(function* () {
  const { status, text } = yield* HttpClient.get(`${location.origin}/icons/icon.svg`);
  yield* expectEqual(status, 200);
  yield* expectEqual((yield* text).includes("<svg"), true);
});

const reportsUnreachableServers: Check = HttpClient.get("http://localhost:1").pipe(
  Effect.flip,
  Effect.flatMap((error) => expectEqual(error.reason._tag, "TransportError")),
);

const notifies: Check = Notifications.use((notifications) =>
  notifications.send({ title: "Contract", body: "Notifications work." }),
);

/**
 * The behaviour every platform must share. Runs against the real thing everywhere: in a browser
 * with `pnpm e2e` and in the desktop app with `pnpm e2e:desktop`. Open `/dev/contract` to see it.
 */
export const contract = {
  "records a measurement": journal,
  "says its version": saysItsVersion,
  "stores values": stores,
  "stores any text": storesAnyText,
  "fetches over HTTP": fetches,
  "reports unreachable servers": reportsUnreachableServers,
  "sends notifications": notifies,
} satisfies Record<string, Check>;
