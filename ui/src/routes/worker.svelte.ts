// The app's one service worker, from the page's side (mobile-experience O1). It is registered at
// `/sw.js` (the hub serves this build's worker there). A new version installs in the background
// and waits; the person is told and reloads when they choose, so nothing changes mid-task.

/** Whether a new version is installed and waiting for the person to reload. */
export const worker = $state({ waiting: false });

let registration: ServiceWorkerRegistration | undefined;
let asked = false;

/** Registers the worker and watches for a new version. Does nothing where there are no workers. */
export async function start(container: ServiceWorkerContainer | undefined = navigator.serviceWorker): Promise<void> {
  if (container === undefined) return;
  // Only a reload the person asked for; the first install also changes the controller.
  container.addEventListener("controllerchange", () => {
    if (asked) location.reload();
  });
  try {
    registration = await container.register("/sw.js");
  } catch (cause) {
    console.warn("offline: the app's worker did not register", cause);
    return;
  }
  const watch = (installing: ServiceWorker | null) =>
    installing?.addEventListener("statechange", () => {
      if (installing.state === "installed" && container.controller) worker.waiting = true;
    });
  if (registration.waiting && container.controller) worker.waiting = true;
  watch(registration.installing);
  registration.addEventListener("updatefound", () => watch(registration?.installing ?? null));
  // An installed app stays open for days: look for a new version whenever it comes back.
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "visible") void registration?.update().catch(() => undefined);
  });
}

/** Moves to the waiting version, and reloads once it has taken over. */
export function update(): void {
  asked = true;
  registration?.waiting?.postMessage({ kind: "update" });
}
