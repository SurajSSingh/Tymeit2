import type { Progress } from "../backend.ts";
import init, { preview } from "./wasm/app_wasm.js";
import wasm from "./wasm/app_wasm_bg.wasm?url";

type Request = { saved: string; file: string; days: number[] };

async function prepare({ saved, file, days }: Request) {
  try {
    await init({ module_or_path: wasm });
    const result = preview(saved, file, days, (...message: Progress) => {
      globalThis.postMessage(message, {});
    });
    globalThis.postMessage(result, {});
  } catch {
    globalThis.postMessage(
      { status: "Error", message: "Could not prepare this backup. Nothing was imported." },
      {},
    );
  }
}
globalThis.addEventListener("message", (event: MessageEvent<Request>) => {
  void prepare(event.data);
});
