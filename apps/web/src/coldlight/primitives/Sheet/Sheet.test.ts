import { fireEvent, render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { createRawSnippet } from "svelte";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { gesture } from "../../motion/gestures.ts";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Sheet.svelte?raw";
import Sheet from "./Sheet.svelte";
import { meta } from "./Sheet.variants.ts";

const text = (html: string) => createRawSnippet(() => ({ render: () => html }));

// jsdom has no showModal(): open and close only set the attribute, as the browser does. Tests run
// under reduced motion (testing/browser.ts), so the sheet appears and goes at once.
const original = {
  showModal: HTMLDialogElement.prototype.showModal,
  close: HTMLDialogElement.prototype.close,
};
beforeAll(() => {
  HTMLDialogElement.prototype.showModal = function (this: HTMLDialogElement) {
    this.setAttribute("open", "");
  };
  HTMLDialogElement.prototype.close = function (this: HTMLDialogElement) {
    this.removeAttribute("open");
    this.dispatchEvent(new Event("close"));
  };
});
afterAll(() => {
  HTMLDialogElement.prototype.showModal = original.showModal;
  HTMLDialogElement.prototype.close = original.close;
});

const base = {
  title: "Go to",
  description: "Every place you can open.",
  closeLabel: "Close",
  children: text("<ul><li><a href='/home'>Home</a></li></ul>"),
};

/** Drags the sheet's top down by `dy` pixels with one pointer. */
async function drag(dialog: HTMLElement, dy: number) {
  const top = dialog.querySelector(".top") as HTMLElement;
  await fireEvent.pointerDown(top, { clientY: 100, pointerId: 1, isPrimary: true, button: 0 });
  await fireEvent.pointerMove(top, { clientY: 100 + dy, pointerId: 1, isPrimary: true });
  await fireEvent.pointerUp(top, { clientY: 100 + dy, pointerId: 1, isPrimary: true, button: 0 });
}

describe("Sheet", () => {
  it("opens as a modal dialog named by its title, described by its description, and takes focus itself", () => {
    render(Sheet, { ...base, open: true });
    const dialog = screen.getByRole("dialog", { name: base.title });
    expect(dialog.hasAttribute("open")).toBe(true);
    expect(document.getElementById(dialog.getAttribute("aria-describedby") ?? "")?.textContent).toBe(base.description);
    expect(document.activeElement).toBe(dialog);
    expect(screen.getByRole("link", { name: "Home" })).toBeTruthy();
  });

  it("stays closed until open is set", () => {
    render(Sheet, { ...base });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("closes by its close button and calls onclose", async () => {
    const onclose = vi.fn();
    render(Sheet, { ...base, open: true, onclose });
    await userEvent.click(screen.getByRole("button", { name: base.closeLabel }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(onclose).toHaveBeenCalledTimes(1);
  });

  it("closes by Escape (the browser's cancel event)", async () => {
    const onclose = vi.fn();
    render(Sheet, { ...base, open: true, onclose });
    const dialog = screen.getByRole("dialog");
    const cancel = new Event("cancel", { cancelable: true });
    await fireEvent(dialog, cancel);
    expect(cancel.defaultPrevented).toBe(true);
    expect(dialog.hasAttribute("open")).toBe(false);
    expect(onclose).toHaveBeenCalledTimes(1);
  });

  it("closes by a tap outside it, on its backdrop, and not by a tap inside it", async () => {
    const onclose = vi.fn();
    render(Sheet, { ...base, open: true, onclose });
    const dialog = screen.getByRole("dialog");
    await fireEvent.click(screen.getByRole("heading", { name: base.title }));
    expect(dialog.hasAttribute("open")).toBe(true);
    await fireEvent.click(dialog);
    expect(dialog.hasAttribute("open")).toBe(false);
    expect(onclose).toHaveBeenCalledTimes(1);
  });

  it("closes when its top is dragged down past the threshold", async () => {
    const onclose = vi.fn();
    render(Sheet, { ...base, open: true, onclose });
    const dialog = screen.getByRole("dialog");
    await drag(dialog, gesture.drag.distance + 10);
    expect(dialog.hasAttribute("open")).toBe(false);
    expect(onclose).toHaveBeenCalledTimes(1);
  });

  it("springs back and stays open after a short drag", async () => {
    const onclose = vi.fn();
    render(Sheet, { ...base, open: true, onclose });
    const dialog = screen.getByRole("dialog");
    await drag(dialog, gesture.drag.flick - 4);
    expect(dialog.hasAttribute("open")).toBe(true);
    expect(dialog.style.transform).toBe("");
    expect(onclose).not.toHaveBeenCalled();
  });

  it("follows a dialog the browser closed on its own (a form with method=dialog)", async () => {
    const onclose = vi.fn();
    render(Sheet, { ...base, open: true, onclose });
    const dialog = screen.getByRole("dialog");
    dialog.removeAttribute("open");
    await fireEvent(dialog, new Event("close"));
    expect(onclose).toHaveBeenCalledTimes(1);
  });

  it("closes without calling onclose when the owner sets open to false", async () => {
    const onclose = vi.fn();
    const { rerender } = render(Sheet, { ...base, open: true, onclose });
    await rerender({ open: false });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(onclose).not.toHaveBeenCalled();
  });

  it("comes from the foot unless told otherwise", () => {
    render(Sheet, { ...base, open: true });
    expect(screen.getByRole("dialog").dataset.side).toBe("bottom");
  });

  it("from the end edge is not dragged away, and still closes by its button and Escape", async () => {
    const onclose = vi.fn();
    render(Sheet, { ...base, open: true, side: "end", onclose });
    const dialog = screen.getByRole("dialog", { name: base.title });
    expect(dialog.dataset.side).toBe("end");
    await drag(dialog, gesture.drag.distance + 40);
    expect(dialog.hasAttribute("open")).toBe(true);
    expect(onclose).not.toHaveBeenCalled();
    await fireEvent(dialog, new Event("cancel", { cancelable: true }));
    expect(dialog.hasAttribute("open")).toBe(false);
    expect(onclose).toHaveBeenCalledTimes(1);
  });

  it("styles every variant it declares, and no other", () => {
    expect(Object.keys(meta.variants)).toEqual(["side"]);
    expectVariantsStyled(meta, source);
  });
});
