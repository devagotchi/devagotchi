import { describe, expect, it } from "vitest";
import type { SessionAnswer } from "../api/generated/identity.ts";
import { ACCESS_CHANGED, Live, type Source } from "../api/live.ts";
import { Access, allows, holds, on, word } from "./access.svelte.ts";

const signedIn: SessionAnswer = {
  builtin: false,
  needs_profile: false,
  signed_in: true,
  name: "Sam",
  staff: true,
  operator: false,
  settings: false,
  permissions: ["service:read", "customers:read"],
  flags: { "notify.push": true, "analytics.dashboards": false, "tenancy.sign_up": "invite_only" },
  entitlements: {},
};

describe("the one answer's rules", () => {
  it("holds a permission only when the engine listed it, and a flag only when it is on", () => {
    expect(holds(signedIn, "customers:read")).toBe(true);
    expect(holds(signedIn, "staff:read")).toBe(false);
    expect(holds(undefined, "service:read")).toBe(false);
    expect(on(signedIn, "notify.push")).toBe(true);
    expect(on(signedIn, "analytics.dashboards")).toBe(false);
    expect(on(signedIn, "tenancy.own_domains")).toBe(false);
    expect(on(signedIn, "tenancy.sign_up")).toBe(false);
    expect(word(signedIn, "tenancy.sign_up")).toBe("invite_only");
  });

  it("allows what a meta.ts declares only when both the permission and the flag are in it", () => {
    expect(allows(signedIn, {})).toBe(true);
    expect(allows(signedIn, { access: "customers:read", flag: "notify.push" })).toBe(true);
    expect(allows(signedIn, { access: "customers:read", flag: "analytics.dashboards" })).toBe(false);
    expect(allows(signedIn, { access: "billing:read" })).toBe(false);
    expect(allows(undefined, {})).toBe(true);
    expect(allows(undefined, { flag: "notify.push" })).toBe(false);
  });
});

describe("the one answer, kept", () => {
  it("is read once, and again whenever the account's stream says access changed", async () => {
    const listeners: Array<(message: MessageEvent<string>) => void> = [];
    const source: Source = () => ({
      addEventListener: ((_: string, heard: (message: MessageEvent<string>) => void) => listeners.push(heard)) as EventSource["addEventListener"],
      close: () => {},
    });
    let reads = 0;
    const access = new Access(async () => {
      reads += 1;
      return { ...signedIn, permissions: reads > 1 ? ["service:read"] : signedIn.permissions };
    }, new Live(source));
    await access.load();
    expect(reads).toBe(1);
    expect(access.answer?.permissions).toEqual(["service:read", "customers:read"]);
    listeners.forEach((heard) => heard(new MessageEvent("message", { data: JSON.stringify({ seq: 3, kind: ACCESS_CHANGED, facts: { why: "role" } }) })));
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(reads).toBe(2);
    expect(access.answer?.permissions).toEqual(["service:read"]);
    access.end();
  });

  it("says it failed only while it holds no answer, and listens to nothing signed out", async () => {
    let opened = 0;
    const source: Source = () => {
      opened += 1;
      return { addEventListener: (() => {}) as EventSource["addEventListener"], close: () => {} };
    };
    const failing = new Access(async () => Promise.reject(new Error("down")), new Live(source));
    await failing.load();
    expect(failing.failed).toBe(true);
    const out = new Access(async () => ({ ...signedIn, signed_in: false }), new Live(source));
    await out.load();
    expect(out.failed).toBe(false);
    expect(opened).toBe(0);
  });
});
