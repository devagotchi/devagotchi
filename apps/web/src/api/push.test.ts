import { describe, expect, it, vi } from "vitest";
import { keyBytes, positionOf, supportOf, turnOff, turnOn, type Browser } from "./push.ts";

/** A browser with the Push API, its permission as given and its subscription, if any. */
function device(permission: NotificationPermission, subscribed: boolean, answer: NotificationPermission = "granted") {
  let subscription: PushSubscription | null = subscribed ? fakeSubscription("https://push.example/old") : null;
  const pushManager = {
    getSubscription: vi.fn(async () => subscription),
    subscribe: vi.fn(async () => (subscription = fakeSubscription("https://push.example/new"))),
  };
  const registration = { pushManager } as unknown as ServiceWorkerRegistration;
  const notification = { permission, requestPermission: vi.fn(async () => answer) };
  const browser: Browser = {
    serviceWorker: {
      getRegistration: vi.fn(async () => registration),
      register: vi.fn(async () => registration),
      ready: Promise.resolve(registration),
    } as unknown as Browser["serviceWorker"],
    push: true,
    notification,
    apple: false,
    installed: false,
  };
  return { browser, pushManager, notification };
}

function fakeSubscription(endpoint: string): PushSubscription {
  return {
    endpoint,
    toJSON: () => ({ endpoint, keys: { p256dh: "BPub", auth: "Auth" } }),
    unsubscribe: vi.fn(async () => true),
  } as unknown as PushSubscription;
}

describe("this device's notifications", () => {
  it("knows what a device can do: ready, Home Screen first on an iPhone, or not at all", () => {
    const ready = device("default", false).browser;
    expect(supportOf(ready)).toBe("ready");
    expect(supportOf({ ...ready, push: false, apple: true, installed: false })).toBe("home-screen");
    expect(supportOf({ ...ready, push: false, apple: true, installed: true })).toBe("unsupported");
    expect(supportOf({ ...ready, serviceWorker: undefined })).toBe("unsupported");
  });

  it("reads whether it is on, off or blocked", async () => {
    expect(await positionOf(device("denied", false).browser)).toBe("blocked");
    expect(await positionOf(device("default", false).browser)).toBe("off");
    expect(await positionOf(device("granted", false).browser)).toBe("off");
    expect(await positionOf(device("granted", true).browser)).toBe("on");
  });

  it("asks the person, then subscribes with the hub's key and gives the subscription for the hub", async () => {
    const { browser, pushManager, notification } = device("default", false);
    const turned = await turnOn(browser, "AQID");
    expect(notification.requestPermission).toHaveBeenCalledOnce();
    expect(pushManager.subscribe).toHaveBeenCalledWith({ userVisibleOnly: true, applicationServerKey: new Uint8Array([1, 2, 3]) });
    expect(turned).toEqual({ kind: "subscribed", endpoint: "https://push.example/new", keys: { p256dh: "BPub", auth: "Auth" } });
  });

  it("keeps a subscription it already has, and subscribes nothing when the person says no", async () => {
    const kept = device("granted", true);
    expect(await turnOn(kept.browser, "AQID")).toMatchObject({ endpoint: "https://push.example/old" });
    expect(kept.pushManager.subscribe).not.toHaveBeenCalled();
    const refused = device("default", false, "denied");
    expect(await turnOn(refused.browser, "AQID")).toEqual({ kind: "blocked" });
    expect(refused.pushManager.subscribe).not.toHaveBeenCalled();
  });

  it("turns off and gives the address the hub should forget, or none when there was none", async () => {
    expect(await turnOff(device("granted", true).browser)).toBe("https://push.example/old");
    expect(await turnOff(device("granted", false).browser)).toBeUndefined();
  });

  it("turns the hub's base64url key into bytes", () => {
    expect([...keyBytes("AQID")]).toEqual([1, 2, 3]);
    expect([...keyBytes("_-8")]).toEqual([255, 239]);
  });
});
