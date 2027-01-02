import { Effect, Layer } from "effect";

import { Backend, type Progress, type JournalView } from "../backend.ts";
import { compute } from "../command.ts";
import init, { about, journal } from "./wasm/app_wasm.js";
import wasm from "./wasm/app_wasm_bg.wasm?url";

function prepare(
  saved: string,
  file: string,
  days: number[],
  progress: (update: Progress) => void,
  signal: AbortSignal,
) {
  return new Promise<JournalView>((resolve) => {
    const worker = new Worker(new URL("./preview.worker.ts", import.meta.url), { type: "module" });
    function finish(result: JournalView) {
      worker.terminate();
      signal.removeEventListener("abort", cancel);
      resolve(result);
    }
    function cancel() {
      finish({ status: "Error", message: "Import cancelled." });
    }
    function failed() {
      finish({ status: "Error", message: "Cannot open the backup reader. Reload and try again." });
    }
    if (signal.aborted) {
      cancel();
      return;
    }
    signal.addEventListener("abort", cancel, { once: true });
    worker.addEventListener("error", failed);
    worker.addEventListener("messageerror", failed);
    worker.addEventListener("message", (event: MessageEvent<Progress | JournalView>) => {
      if (Array.isArray(event.data)) progress(event.data);
      else finish(event.data);
    });
    worker.postMessage({ saved, file, days }, []);
  });
}

/** Runs `app-core` in the browser, as WebAssembly. */
export const WebBackend = Layer.effect(
  Backend,
  Effect.promise(() => init({ module_or_path: wasm })).pipe(
    Effect.as({
      preview: (saved, file, days, progress, signal) =>
        compute("preview", () => prepare(saved, file, days, progress, signal)),
      journal: (saved, action, days) => compute("journal", () => journal(saved, action, days)),
      about: compute("about", about),
    }),
  ),
);
