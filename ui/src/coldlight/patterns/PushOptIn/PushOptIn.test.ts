import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import PushOptIn from "./PushOptIn.svelte";
import type { PushOptInWords } from "./PushOptIn.variants.ts";

const words: PushOptInWords = {
  label: "Notify this device",
  checking: "Checking…",
  hintOn: (n) => `On; ${n} get them.`,
  hintOff: (n) => `Off; ${n} get them.`,
  cannot: {
    hub: { title: "No push here", body: "Ask the operator." },
    browser: { title: "This browser cannot", body: "Use another." },
    "home-screen": { title: "Home Screen first", body: "Add it, then open it." },
  },
  blocked: { title: "Blocked", body: "Allow them in site settings." },
  test: "Send a test",
  tested: (n) => ({ title: `Sent to ${n}`, body: "Answer it on your phone." }),
};

describe("PushOptIn", () => {
  it("is a switch named by its words, its hint saying how many devices get them", async () => {
    const onchange = vi.fn();
    render(PushOptIn, { state: { kind: "off", phones: 2 }, words, onchange });
    const control = screen.getByRole("switch", { name: words.label });
    expect(document.getElementById(control.getAttribute("aria-describedby") ?? "")?.textContent).toBe(words.hintOff(2));
    await userEvent.click(control);
    expect(onchange).toHaveBeenCalledWith(true);
    expect(screen.queryByRole("button", { name: words.test })).toBeNull();
  });

  it("offers the test only when on, and waits while it is sent or while a flip is under way", async () => {
    const ontest = vi.fn();
    const { rerender } = render(PushOptIn, { state: { kind: "on", phones: 1 }, words, ontest });
    await userEvent.click(screen.getByRole("button", { name: words.test }));
    expect(ontest).toHaveBeenCalledOnce();
    await rerender({ state: { kind: "on", phones: 1 }, words, ontest, testing: true });
    expect(screen.getByRole("button", { name: words.test }).getAttribute("aria-busy")).toBe("true");
    await rerender({ state: { kind: "on", phones: 1 }, words, ontest, busy: true });
    expect(screen.getByRole("switch", { name: words.label }).getAttribute("aria-busy")).toBe("true");
    expect(screen.getByRole("button", { name: words.test }).hasAttribute("disabled")).toBe(true);
  });

  it("says why it cannot, or how to unblock, in place of a switch", () => {
    for (const why of ["hub", "browser", "home-screen"] as const) {
      const { unmount } = render(PushOptIn, { state: { kind: "cannot", why }, words });
      expect(screen.queryByRole("switch")).toBeNull();
      expect(screen.getByText(words.cannot[why].title)).toBeTruthy();
      unmount();
    }
    render(PushOptIn, { state: { kind: "blocked", phones: 0 }, words });
    expect(screen.queryByRole("switch")).toBeNull();
    expect(screen.getByText(words.blocked.body)).toBeTruthy();
  });

  it("announces what happened: the test's reach, or the failure in the hub's words", () => {
    const { unmount } = render(PushOptIn, { state: { kind: "on", phones: 3 }, words, outcome: { kind: "tested", phones: 3 } });
    expect(screen.getByRole("status").textContent).toContain("Sent to 3");
    unmount();
    render(PushOptIn, { state: { kind: "off", phones: 0 }, words, outcome: { kind: "failed", title: "Not turned on", message: "The hub could not reach its store." } });
    expect(screen.getByRole("alert").textContent).toContain("The hub could not reach its store.");
  });

  it("says it is checking while the browser and the hub are read", () => {
    render(PushOptIn, { state: { kind: "checking" }, words });
    expect(screen.getByRole("status").textContent).toBe(words.checking);
  });
});
