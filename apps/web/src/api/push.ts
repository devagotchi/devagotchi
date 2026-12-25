// This device's notifications, from the browser's side (mobile-experience O1; the operator,
// 2026-12-20: "clear notifications" so a person can be away while their AI keeps working):
// whether it can get them, whether it has them, and turning them on and off. The hub's side is
// `notify_push_*` (generated/notify.ts): the key a browser subscribes with, keeping the
// subscription, and a test. The app's one service worker (`/sw.js`, src/service-worker) shows
// each push, and subscribes again by itself when the push service replaces a subscription.

/** What this device can do: get notifications, only once installed to the Home Screen (an
 *  iPhone or iPad's browser), or not at all. */
export type Support = "ready" | "home-screen" | "unsupported";

/** The parts of the browser this uses, so a test can give its own. */
export interface Browser {
  serviceWorker?: Pick<ServiceWorkerContainer, "getRegistration" | "register" | "ready">;
  /** Whether the browser has the Push API (`PushManager`). */
  push: boolean;
  notification?: { readonly permission: NotificationPermission; requestPermission(): Promise<NotificationPermission> };
  /** An iPhone or iPad, where a page gets notifications only from the Home Screen. */
  apple: boolean;
  /** Opened from the Home Screen (an installed app), not a browser tab. */
  installed: boolean;
}

/** This browser, read from the page's globals. */
export function browser(): Browser {
  const touchMac = navigator.platform === "MacIntel" && navigator.maxTouchPoints > 1;
  return {
    serviceWorker: "serviceWorker" in navigator ? navigator.serviceWorker : undefined,
    push: "PushManager" in window,
    notification: "Notification" in window ? Notification : undefined,
    apple: /iPad|iPhone|iPod/.test(navigator.userAgent) || touchMac,
    installed:
      window.matchMedia?.("(display-mode: standalone)").matches === true ||
      (navigator as Navigator & { standalone?: boolean }).standalone === true,
  };
}

export function supportOf(device: Browser): Support {
  if (device.serviceWorker && device.push && device.notification) return "ready";
  return device.apple && !device.installed ? "home-screen" : "unsupported";
}

/** The app's worker registration, registering it when the page has not yet. */
async function registration(device: Browser): Promise<ServiceWorkerRegistration> {
  const container = device.serviceWorker;
  if (!container) throw new Error("This browser has no service workers.");
  return (await container.getRegistration()) ?? (await container.register("/sw.js"));
}

/** Where this device is now: blocked by the person, on (subscribed), or off. */
export type Position = "blocked" | "on" | "off";

export async function positionOf(device: Browser): Promise<Position> {
  if (device.notification?.permission === "denied") return "blocked";
  if (device.notification?.permission !== "granted") return "off";
  const subscription = await (await registration(device)).pushManager.getSubscription();
  return subscription ? "on" : "off";
}

/** The key as `PushManager.subscribe` takes it: base64url to bytes. */
export function keyBytes(base64url: string): Uint8Array<ArrayBuffer> {
  const padded = base64url.replace(/-/g, "+").replace(/_/g, "/") + "=".repeat((4 - (base64url.length % 4)) % 4);
  const raw = atob(padded);
  const out = new Uint8Array(new ArrayBuffer(raw.length));
  for (let i = 0; i < raw.length; i++) out[i] = raw.charCodeAt(i);
  return out;
}

/** What turning on gives: this device's subscription for the hub, or the person said no. */
export type TurnedOn = { kind: "subscribed"; endpoint: string; keys: { p256dh: string; auth: string } } | { kind: "blocked" };

/** Asks the person (it must follow their tap) and subscribes with the hub's `key`. The caller
 *  sends the subscription to the hub (`notify_push_subscribe`). */
export async function turnOn(device: Browser, key: string): Promise<TurnedOn> {
  const asked = await device.notification?.requestPermission();
  if (asked !== "granted") return { kind: "blocked" };
  await registration(device);
  const ready = await device.serviceWorker!.ready;
  const subscription =
    (await ready.pushManager.getSubscription()) ??
    (await ready.pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: keyBytes(key) }));
  const json = subscription.toJSON();
  const p256dh = json.keys?.p256dh;
  const auth = json.keys?.auth;
  if (!json.endpoint || !p256dh || !auth) throw new Error("The browser gave a subscription without its keys.");
  return { kind: "subscribed", endpoint: json.endpoint, keys: { p256dh, auth } };
}

/** Stops this device's notifications, and gives the address it had, for the hub to forget
 *  (`notify_push_unsubscribe`); none when it had none. */
export async function turnOff(device: Browser): Promise<string | undefined> {
  const subscription = await (await registration(device)).pushManager.getSubscription();
  if (!subscription) return undefined;
  await subscription.unsubscribe();
  return subscription.endpoint;
}
