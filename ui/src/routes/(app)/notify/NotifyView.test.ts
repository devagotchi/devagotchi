import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { ApiError } from "../../../api/call.ts";
import { notifyPushGet, notifyPushSubscribe, notifyPushTest, notifyPushUnsubscribe } from "../../../api/generated/notify.ts";
import NotifyView from "./NotifyView.svelte";
import { content } from "./content.ts";
import { firstDevice, notifying, silentHub } from "./fixtures.ts";
import { deviceOf } from "./state.ts";

describe("NotifyView", () => {
  it("offers to turn this device on, saying what it is for", async () => {
    const onchange = vi.fn();
    render(NotifyView, { view: { kind: "shown", device: deviceOf(firstDevice, "ready", "off"), key: "k" }, onchange });
    const control = screen.getByRole("switch", { name: content.push.label });
    expect(control.getAttribute("aria-checked")).toBe("false");
    expect(screen.getByText(content.push.hintOff(0))).toBeTruthy();
    await userEvent.click(control);
    expect(onchange).toHaveBeenCalledWith(true);
  });

  it("when on, counts the person's devices and sends a test", async () => {
    const ontest = vi.fn();
    render(NotifyView, { view: { kind: "shown", device: deviceOf(notifying, "ready", "on"), key: "k" }, ontest });
    expect(screen.getByRole("switch", { name: content.push.label }).getAttribute("aria-checked")).toBe("true");
    expect(screen.getByText(content.push.hintOn(1))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.push.test }));
    expect(ontest).toHaveBeenCalledOnce();
  });

  it("says what the test did, and why a change failed, in the hub's words", () => {
    const { unmount } = render(NotifyView, {
      view: { kind: "shown", device: { kind: "on", phones: 2 }, key: "k" },
      outcome: { kind: "tested", phones: 2 },
    });
    expect(screen.getByRole("status").textContent).toContain(content.push.tested(2).title);
    unmount();
    render(NotifyView, {
      view: { kind: "shown", device: { kind: "on", phones: 1 }, key: "k" },
      outcome: { kind: "failed", title: content.refusals.no_phone!, message: "Turn on notifications for this phone first." },
    });
    expect(screen.getByRole("alert").textContent).toContain("Turn on notifications for this phone first.");
  });

  it("never offers a switch that cannot work: it says why, the hub first, then the browser", () => {
    expect(deviceOf(silentHub, "ready", "off")).toEqual({ kind: "cannot", why: "hub" });
    expect(deviceOf(notifying, "home-screen", undefined)).toEqual({ kind: "cannot", why: "home-screen" });
    expect(deviceOf(notifying, "unsupported", undefined)).toEqual({ kind: "cannot", why: "browser" });
    render(NotifyView, { view: { kind: "shown", device: deviceOf(notifying, "home-screen", undefined), key: "k" } });
    expect(screen.queryByRole("switch")).toBeNull();
    expect(screen.getByText(content.push.cannot["home-screen"].title)).toBeTruthy();
  });

  it("tells a person who blocked notifications how to allow them", () => {
    render(NotifyView, { view: { kind: "shown", device: { kind: "blocked", phones: 0 }, key: "k" } });
    expect(screen.queryByRole("switch")).toBeNull();
    expect(screen.getByText(content.push.blocked.title)).toBeTruthy();
  });

  it("opens the phone app and approvals from the hub's own pages", async () => {
    const onpage = vi.fn();
    render(NotifyView, { view: { kind: "loading" }, onpage });
    await userEvent.click(screen.getByRole("button", { name: content.phone.app }));
    await userEvent.click(screen.getByRole("button", { name: content.phone.approvals }));
    expect(onpage.mock.calls).toEqual([["/app"], ["/approvals"]]);
  });

  it("says when it could not read, with the hub's words and a retry", async () => {
    const onretry = vi.fn();
    render(NotifyView, { view: { kind: "refused", error: new ApiError("sign_in_required", "Sign in to turn notifications on for this phone.", "/auth/login", 401) }, onretry });
    expect(screen.getByText(content.refusals.sign_in_required!)).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.retry }));
    expect(onretry).toHaveBeenCalledOnce();
  });

  it("says plainly, in the hub's words, when notifications are not available here yet, with no retry", () => {
    const words = "Phone notifications are not available on this hub yet. What waits for you is on Asks.";
    render(NotifyView, { view: { kind: "refused", error: new ApiError("not_available", words, "Nothing to do.", 404) } });
    expect(screen.getByText(content.refusals.not_available!)).toBeTruthy();
    expect(screen.getByText(words)).toBeTruthy();
    expect(screen.queryByRole("button", { name: content.retry })).toBeNull();
    expect(screen.queryByRole("alert")).toBeNull();
    expect(notifyPushGet.flag).toBe("notify.push");
  });

  it("has words for every refusal its endpoints declare, and a place in the navigation", async () => {
    for (const endpoint of [notifyPushGet, notifyPushSubscribe, notifyPushUnsubscribe, notifyPushTest]) {
      for (const code of endpoint.refusals) expect(content.refusals[code], `${endpoint.name}: ${code}`).toBeTruthy();
    }
    const { meta } = await import("./meta.ts");
    expect(meta.label).toBe("Notifications");
  });
});
