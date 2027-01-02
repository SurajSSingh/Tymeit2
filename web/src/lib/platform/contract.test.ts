import { it } from "@effect/vitest";
import { Effect } from "effect";

import { contract } from "./contract.ts";
import { WebPlatform } from "./web/index.ts";

// The checks that need no server or real browser, for quick feedback. `pnpm e2e` runs all of them.
const names = [
  "records a measurement",
  "saves timer answers",
  "imports timer suggestions",
  "says its version",
  "stores values",
  "stores any text",
] as const;

for (const name of names) {
  it.effect(name, () => contract[name].pipe(Effect.provide(WebPlatform)));
}
