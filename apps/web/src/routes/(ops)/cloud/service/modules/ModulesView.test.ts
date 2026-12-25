import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { flagsSet } from "../../../../../api/generated/flags.ts";
import { modulesList } from "../../../../../api/generated/modules.ts";
import ModulesView from "./ModulesView.svelte";
import { content } from "./content.ts";
import { byRules, connections, failing, readOnly, refused, turnedOff, working } from "./fixtures.ts";
import { rulesFor } from "./state.ts";

// jsdom has no showModal(): open and close only set the attribute, as the browser does.
const original = { showModal: HTMLDialogElement.prototype.showModal, close: HTMLDialogElement.prototype.close };
beforeAll(() => {
  HTMLDialogElement.prototype.showModal = function (this: HTMLDialogElement) {
    this.setAttribute("open", "");
  };
  HTMLDialogElement.prototype.close = function (this: HTMLDialogElement) {
    this.removeAttribute("open");
  };
});
afterAll(() => {
  HTMLDialogElement.prototype.showModal = original.showModal;
  HTMLDialogElement.prototype.close = original.close;
});

const theSwitch = { name: new RegExp(content.switch("Connections")) };

describe("ModulesView", () => {
  it("shows each module with what it does, how it is and where it is used", () => {
    render(ModulesView, { view: { kind: "shown", answer: working } });
    expect(screen.getByText(connections.holds)).toBeTruthy();
    expect(screen.getByText(content.health.working ?? "")).toBeTruthy();
    expect(screen.getByRole("link", { name: "Connections" }).getAttribute("href")).toBe("/connections");
    expect(screen.getByText(content.edition)).toBeTruthy();
    expect(screen.getByText(content.always)).toBeTruthy();
  });

  it("asks before it turns one off, and turns it on at once", async () => {
    const onturn = vi.fn();
    const { unmount } = render(ModulesView, { view: { kind: "shown", answer: working }, onturn });
    await userEvent.click(screen.getByRole("switch", theSwitch));
    expect(onturn).not.toHaveBeenCalled();
    await userEvent.click(screen.getByRole("button", { name: content.confirm.yes }));
    expect(onturn).toHaveBeenCalledWith(connections, false);
    unmount();
    render(ModulesView, { view: { kind: "shown", answer: turnedOff }, onturn });
    await userEvent.click(screen.getByRole("switch", theSwitch));
    expect(onturn).toHaveBeenLastCalledWith(turnedOff.modules[0], true);
  });

  it("offers no switch where rules decide or a role may not, and says why", () => {
    const { unmount } = render(ModulesView, { view: { kind: "shown", answer: byRules } });
    expect(screen.queryByRole("switch")).toBeNull();
    expect(screen.getByRole("link", { name: content.customLink }).getAttribute("href")).toBe(content.customPath("connections.on"));
    unmount();
    render(ModulesView, { view: { kind: "shown", answer: readOnly } });
    expect(screen.queryByRole("switch")).toBeNull();
    expect(screen.getByText(content.noPermission)).toBeTruthy();
  });

  it("says why one is not working", () => {
    render(ModulesView, { view: { kind: "shown", answer: failing } });
    expect(screen.getByText(content.health.failing ?? "")).toBeTruthy();
    expect(screen.getByText(failing.modules[0]?.health.note ?? "")).toBeTruthy();
  });

  it("turns a flag off with one rule for everyone and on with what it ships with", () => {
    expect(rulesFor(false)).toEqual([{ when: [], value: false }]);
    expect(rulesFor(true)).toEqual([]);
  });

  it("names a refusal in words, with words for every refusal its endpoints declare", () => {
    render(ModulesView, { view: { kind: "refused", error: refused } });
    expect(screen.getByText(content.refusals.not_permitted ?? "")).toBeTruthy();
    for (const endpoint of [modulesList, flagsSet]) {
      for (const code of endpoint.refusals) expect(content.refusals[code], `${endpoint.name} ${code}`).toBeTruthy();
    }
  });
});
