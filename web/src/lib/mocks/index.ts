import { Effect, Layer } from "effect";
import { HttpClient, HttpClientError } from "effect/http";

import { Notifications, NotificationsBlocked } from "../platform/notifications.ts";
import type { Platform, PlatformLayer } from "../platform/platform.ts";

/**
 * Situations that are hard to reach by hand. During development, `/?mock=<name>` switches one on;
 * repeat the parameter to combine several. Everything a scenario does not replace stays real.
 */
const scenarios = {
  "notifications-blocked": Layer.succeed(Notifications, {
    send: () => Effect.fail(new NotificationsBlocked()),
  }),
  offline: Layer.succeed(
    HttpClient.HttpClient,
    HttpClient.make((request) =>
      Effect.fail(
        new HttpClientError.HttpClientError({
          reason: new HttpClientError.TransportError({ request }),
        }),
      ),
    ),
  ),
} satisfies Record<string, Layer.Layer<never, never, Platform>>;

const isScenario = (name: string): name is keyof typeof scenarios => Object.hasOwn(scenarios, name);

export const withScenarios = (platform: PlatformLayer, names: readonly string[]): PlatformLayer => {
  let layer = platform;
  for (const name of names) {
    if (!isScenario(name)) {
      throw new Error(`Unknown mock "${name}". Known: ${Object.keys(scenarios).join(", ")}`);
    }
    const scenario: Layer.Layer<never, never, Platform> = scenarios[name];
    layer = scenario.pipe(Layer.provideMerge(layer));
  }
  return layer;
};
