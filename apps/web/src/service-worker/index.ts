// The app's one service worker (mobile-experience O1). The hub serves it at `/sw.js`, from this
// build. It keeps this version's files and pages so the app opens at once and offline, keeps
// the frame of the hub's own phone pages, shows the hub's pushes, and changes version only when
// the person reloads (`routes/worker.svelte.ts`). Which request goes which way: `route.ts`.

import { assets, immutable, prerendered } from "$app/manifest";
import { version } from "$app/env";
import { self } from "$app/service-worker";
import { notification, opens, payload, site } from "./notify.ts";
import { build, HUB_FRAME, HUB_OFFLINE, keepable, MANIFEST, route } from "./route.ts";

/** This version's files and pages, dropped when the next version takes over. */
const BUILD = `build-${version}`;
/** The hub's own frame and manifest, refreshed whenever the hub answers. */
const FRAME = "hub-frame";
const built = build(immutable, assets, prerendered, self.location.href);

self.addEventListener("install", (event) => {
  event.waitUntil(
    (async () => {
      // Every file of this build, or this version does not install and the one before it
      // stays (a new one is tried at the next visit).
      const cache = await caches.open(BUILD);
      await cache.addAll([...built.files]);
      // Each page the hub lets it keep; one it answers per request is left to the hub.
      await Promise.all(
        [...built.pages].map(async (page) => {
          const answer = await fetch(page).catch(() => undefined);
          if (answer && keepable(answer)) await cache.put(page, answer);
        }),
      );
      // The hub's frame is the hub's: kept when it answers, and the worker installs either way.
      const frame = await caches.open(FRAME);
      const wanted = [HUB_OFFLINE, ...HUB_FRAME, MANIFEST];
      const kept = await Promise.allSettled(wanted.map((path) => frame.add(path)));
      const missed = wanted.filter((_, at) => kept[at]?.status === "rejected");
      if (missed.length > 0) console.warn("offline: the hub did not answer for", missed.join(", "));
    })(),
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    (async () => {
      const names = await caches.keys();
      await Promise.all(names.filter((name) => name !== BUILD && name !== FRAME).map((name) => caches.delete(name)));
      await self.clients.claim();
    })(),
  );
});

/** This version's copy of `key`, else the hub's answer, kept when the hub lets it be. */
async function kept(key: string, request: Request): Promise<Response> {
  const cache = await caches.open(BUILD);
  const copy = await cache.match(key);
  if (copy) return copy;
  const answer = await fetch(request);
  if (keepable(answer)) await cache.put(key, answer.clone());
  return answer;
}

/** The hub's answer for `key`, kept; the kept copy when the hub cannot be reached. */
async function fresh(key: string, request: Request | string): Promise<Response> {
  const cache = await caches.open(FRAME);
  try {
    const answer = await fetch(request);
    if (answer.ok && !answer.redirected) await cache.put(key, answer.clone());
    return answer;
  } catch (cause) {
    const copy = await cache.match(key);
    if (copy) return copy;
    throw cause;
  }
}

self.addEventListener("fetch", (event) => {
  const request = event.request;
  const answer = route(request.method, request.mode === "navigate", new URL(request.url), self.location.origin, built);
  switch (answer.kind) {
    case "build":
    case "page":
      event.respondWith(kept(answer.key, request));
      break;
    case "hub-page":
      event.respondWith(
        fetch(request).catch(async (cause: unknown) => {
          const offline = await (await caches.open(FRAME)).match(HUB_OFFLINE);
          if (offline) return offline;
          throw cause;
        }),
      );
      break;
    case "hub-frame":
      event.respondWith(fresh(answer.key, request));
      break;
    case "hub":
      // Not answered here: the browser asks the hub itself.
      break;
  }
});

/** The hub's manifest, from the hub or the kept copy; nothing when neither has it. */
async function manifest(): Promise<unknown> {
  try {
    return await (await fresh(MANIFEST, MANIFEST)).json();
  } catch {
    return undefined;
  }
}

self.addEventListener("push", (event) => {
  const push = payload(() => event.data?.json());
  event.waitUntil(
    (async () => {
      // A dot on the app's icon until the app opens and says how many.
      await self.navigator.setAppBadge?.().catch(() => undefined);
      const { title, options } = notification(push, site(await manifest()));
      await self.registration.showNotification(title, options);
    })(),
  );
});

// The push service replaced this phone's subscription: subscribe again with the same key and
// tell the hub, so pushes keep arriving without anyone opening the app.
interface SubscriptionChange extends ExtendableEvent {
  oldSubscription?: PushSubscription | null;
  newSubscription?: PushSubscription | null;
}
self.addEventListener("pushsubscriptionchange", (raw) => {
  const event = raw as SubscriptionChange;
  const options = event.oldSubscription?.options;
  const next = event.newSubscription
    ? Promise.resolve(event.newSubscription)
    : options
      ? self.registration.pushManager.subscribe(options)
      : Promise.reject(new Error("the old subscription carries no options"));
  event.waitUntil(
    next
      .then((subscription) =>
        fetch("/push/subscribe", {
          method: "POST",
          credentials: "same-origin",
          headers: { "content-type": "application/json" },
          body: JSON.stringify(subscription.toJSON()),
        }),
      )
      .catch((cause: unknown) => console.warn("push: could not subscribe again", cause)),
  );
});

self.addEventListener("notificationclick", (event) => {
  event.notification.close();
  const target = opens(event.notification.data, self.location.origin);
  event.waitUntil(
    (async () => {
      const windows = await self.clients.matchAll({ type: "window", includeUncontrolled: true });
      const open = windows.find((window) => window.url === target);
      if (open) await open.focus();
      else await self.clients.openWindow(target);
    })(),
  );
});

// The app asks for the waiting version once the person chose to reload.
self.addEventListener("message", (event) => {
  if ((event.data as { kind?: unknown } | null)?.kind === "update") void self.skipWaiting();
});
