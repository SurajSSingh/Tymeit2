import { Layer } from "effect";
import { FetchHttpClient } from "effect/http";

import type { PlatformLayer } from "../platform.ts";
import { WebBackend } from "./backend.ts";
import { WebNotifications } from "./notifications.ts";
import { ServiceWorker } from "./service-worker.ts";
import { webStorage } from "./storage.ts";

/** Any browser, including the installed web app. */
export const WebPlatform: PlatformLayer = Layer.mergeAll(
  WebBackend,
  WebNotifications,
  FetchHttpClient.layer,
  webStorage("tymeit"),
  ServiceWorker,
);
