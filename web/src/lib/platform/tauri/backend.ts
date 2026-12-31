import { Layer } from "effect";

import { Backend } from "../backend.ts";
import { compute } from "../command.ts";
import { commands, type JournalView } from "./bindings.ts";

// JSON transports non-finite floats as null. Reject such a response before displaying or saving it.
type Finite<T> = T extends null ? never : T extends object ? { [K in keyof T]: Finite<T[K]> } : T;
function hasNumbers(value: JournalView): value is Finite<JournalView> {
  return (
    value.status === "Error" ||
    (value.spans.every((s) => s.start !== null && s.end !== null) &&
      value.entries.every((e) => e.at !== null) &&
      value.series.every(({ tracker, days }) =>
        [tracker.started, tracker.min, tracker.max, tracker.step, ...days].every((n) => n !== null),
      ))
  );
}

/**
 * Calls the Rust commands. Does not compile if `Backend` and the generated bindings disagree.
 *
 * Call `toWellFormed` on text. Rust rejects half an emoji, which browsers replace for WebAssembly, but
 * only in plain text: inside an object, `platform/web` has to do the same.
 */
export const TauriBackend = Layer.succeed(Backend, {
  journal: (saved, action, days) =>
    compute("journal", async () => {
      const result = await commands.journal(saved, action, days);
      if (!hasNumbers(result)) throw new Error("Invalid measurements");
      return result;
    }),
  about: compute("about", () => commands.about()),
});
