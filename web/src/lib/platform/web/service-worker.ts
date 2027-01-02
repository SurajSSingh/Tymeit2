import { Layer } from "effect";

import { Updates } from "../platform.ts";

function activate(worker: ServiceWorker) {
  if (worker.state === "activated" || worker.state === "redundant") {
    location.reload();
    return;
  }
  // Other tabs might have drafts. Only reload the tab that requested the update.
  navigator.serviceWorker.addEventListener(
    "controllerchange",
    () => {
      location.reload();
    },
    {
      once: true,
    },
  );
  worker.postMessage("apply-update", []);
}

function observe(
  registration: ServiceWorkerRegistration,
  offer: (apply: () => void) => void,
  signal: AbortSignal,
) {
  const check = () => {
    const worker = registration.waiting;
    if (worker && registration.active)
      offer(() => {
        activate(worker);
      });
  };
  const installing = () =>
    registration.installing?.addEventListener("statechange", check, { signal });
  registration.addEventListener("updatefound", installing, { signal });
  installing();
  check();

  // An installed app can remain open between launches for days.
  let checked = Date.now();
  document.addEventListener(
    "visibilitychange",
    () => {
      if (document.hidden || Date.now() - checked < 3600000) return;
      checked = Date.now();
      void registration.update().catch(() => undefined);
    },
    { signal },
  );
}

async function register(offer: (apply: () => void) => void, signal: AbortSignal) {
  try {
    const registration = await navigator.serviceWorker.register(
      import.meta.env.BASE_URL + "service-worker.js",
    );
    if (!signal.aborted) observe(registration, offer, signal);
  } catch (error) {
    console.warn("Offline support is unavailable", error);
  }
}

export const ServiceWorker = Layer.succeed(Updates, {
  watch(offer, signal) {
    if (!signal.aborted && import.meta.env.PROD && "serviceWorker" in navigator) {
      void register(offer, signal);
    }
  },
});
