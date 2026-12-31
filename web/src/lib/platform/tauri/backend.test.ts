import { expect, it } from "@effect/vitest";
import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { Cause, Effect, Exit } from "effect";
import { afterEach } from "vite-plus/test";

import { Backend } from "../backend.ts";
import { TauriBackend } from "./backend.ts";

const about = Backend.use((backend) => backend.about).pipe(Effect.provide(TauriBackend));

afterEach(clearMocks);

it.effect("calls the Rust command", () =>
  Effect.gen(function* () {
    mockIPC((command) => ({ version: command }));
    expect(yield* about).toEqual({ version: "about" });
  }),
);

it.effect("treats IPC failures as defects", () =>
  Effect.gen(function* () {
    mockIPC(() => Promise.reject("Command about not found"));
    const exit = yield* Effect.exit(about);
    expect(Exit.isFailure(exit) && Cause.hasDies(exit.cause)).toBe(true);
  }),
);
