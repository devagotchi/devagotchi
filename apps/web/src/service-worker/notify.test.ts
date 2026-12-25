import { describe, expect, it } from "vitest";
import { APPROVALS, notification, opens, payload, site } from "./notify.ts";

const origin = "https://app.example.test";

describe("a push as a notification", () => {
  it("names the hub its manifest names, so a hub with its own site shows its own name", () => {
    const hub = site({ name: "Lumen Relay", short_name: "Lumen", icons: [{ src: "/assets/icon.1a2b.svg" }] });
    expect(hub).toEqual({ name: "Lumen Relay", icon: "/assets/icon.1a2b.svg" });
    const { title, options } = notification({}, hub);
    expect(title).toBe("Lumen Relay");
    expect(options.icon).toBe("/assets/icon.1a2b.svg");
    expect(options.data).toEqual({ url: APPROVALS });
    expect(options.requireInteraction).toBe(true);
  });

  it("shows what the hub sent", () => {
    const push = payload(() => ({ title: "Root step waiting", body: "Claude asks to run a command as root on dabo", url: "/machines/root-steps/rs_1", tag: "rs_1" }));
    const { title, options } = notification(push, site({ name: "Lumen Relay" }));
    expect(title).toBe("Root step waiting");
    expect(options.body).toBe("Claude asks to run a command as root on dabo");
    expect(options.data).toEqual({ url: "/machines/root-steps/rs_1" });
    expect(options.tag).toBe("rs_1");
  });

  it("still notifies when the push or the manifest cannot be read", () => {
    const broken = payload(() => {
      throw new SyntaxError("not JSON");
    });
    expect(broken).toEqual({});
    expect(site(undefined)).toEqual({ name: "", icon: undefined });
    expect(notification(broken, site(undefined)).options.body).toBe("Something is waiting for your approval.");
  });

  it("opens the notification's page on this hub, never another site", () => {
    expect(opens({ url: "/machines/root-steps/rs_1" }, origin)).toBe(`${origin}/machines/root-steps/rs_1`);
    expect(opens({ url: "https://evil.example.test/phish" }, origin)).toBe(`${origin}${APPROVALS}`);
    expect(opens(null, origin)).toBe(`${origin}${APPROVALS}`);
  });
});
