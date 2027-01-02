import { Arbitrary, Effect, Equal, Schema } from "effect";
import { HttpClient } from "effect/http";
import { KeyValueStore } from "effect/persistence";

import { Backend } from "./backend.ts";
import { Notifications } from "./notifications.ts";
import { AtomicWrite, Updates, type Platform } from "./platform.ts";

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

const watchesUpdates: Check = Effect.gen(function* () {
  const updates = yield* Updates;
  let offered = false;
  updates.watch(() => {
    offered = true;
  }, AbortSignal.abort());
  yield* expectEqual(offered, false);
});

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

const stopwatch: Check = Effect.gen(function* () {
  const backend = yield* Backend;
  const timer = { type: "Timer", tag: "sleep" } as const;
  const start = yield* backend.journal("", { ...timer, id: "start", at: 1000 }, []);
  if (start.status === "Error") return yield* Effect.fail(start.message);
  const stop = yield* backend.journal(start.saved, { ...timer, id: "stop", at: 61000 }, []);
  if (stop.status === "Error") return yield* Effect.fail(stop.message);
  yield* expectEqual(start.report.questions.length, 0);
  yield* expectEqual(
    stop.report.questions.map((q) => q.tag),
    ["groggy", "rested"],
  );
  const result = yield* backend.journal(
    stop.saved,
    {
      type: "Answer",
      tag: "sleep",
      id: "stop",
      answers: [{ tag: "rested", value: "4" }],
    },
    [],
  );
  yield* expectEqual(result.status === "Ready" && result.entries[0]?.text, "#sleep(60) #rested(4)");
});

const suggestions: Check = Effect.scoped(
  Effect.gen(function* () {
    const backend = yield* Backend;
    const events = [1700000000, 1700086400].map((end) => ({
      end,
      note: "#sleep(18000) #energy(3)",
    }));
    const file = JSON.stringify({
      events,
      trackers: { sleep: { type: "timer" }, energy: { type: "range" } },
    });
    const messages: string[] = [];
    const preview = yield* backend.preview(
      "",
      file,
      [],
      (message) => {
        messages.push(message[0]);
      },
      yield* Effect.abortSignal,
    );
    yield* expectEqual(messages.length > 0, true);
    if (preview.status === "Error") return yield* Effect.fail(preview.message);
    const links = preview.report.suggestions.map((s) => s.link);
    const linked = yield* backend.journal(preview.saved, { type: "LinkQuestions", links }, []);
    yield* expectEqual(
      linked.status === "Ready" &&
        linked.series.find((s) => s.tracker.tag === "sleep")?.tracker.after?.[0]?.tag,
      "energy",
    );
  }),
);

const stores: Check = Effect.gen(function* () {
  const store = KeyValueStore.prefix(yield* KeyValueStore.KeyValueStore, "contract:");
  yield* store.clear;
  yield* expectEqual(yield* store.get("a"), undefined);
  yield* store.remove("a");

  const writer = yield* AtomicWrite;
  const results = yield* Effect.forEach(
    ["1", "2"],
    (value) => writer.replace("contract:a", undefined, value),
    { concurrency: "unbounded" },
  );
  yield* expectEqual(results.filter(Boolean).length, 1);
  yield* expectEqual(yield* store.get("a"), results[0] === true ? "1" : "2");
  yield* expectEqual(yield* writer.replace("contract:a", "stale", "3"), false);
  if (writer.paired) {
    const pair = { key: "contract:b", value: "history" };
    yield* expectEqual(yield* writer.replace("contract:a", "stale", "3", pair), false);
    yield* expectEqual(yield* store.get("b"), undefined);
    yield* expectEqual(yield* writer.replace("contract:a", yield* store.get("a"), "3", pair), true);
    yield* expectEqual(yield* store.get("b"), "history");
  }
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
  "saves timer answers": stopwatch,
  "imports timer suggestions": suggestions,
  "can cancel update notices": watchesUpdates,
  "says its version": saysItsVersion,
  "stores values": stores,
  "stores any text": storesAnyText,
  "fetches over HTTP": fetches,
  "reports unreachable servers": reportsUnreachableServers,
  "sends notifications": notifies,
} satisfies Record<string, Check>;
