import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { asksList } from "../../../api/generated/input.ts";
import AsksView from "./AsksView.svelte";
import { content } from "./content.ts";
import { asks, none } from "./fixtures.ts";

describe("AsksView", () => {
  it("lists every ask with its kind and who asked, each opening its one page", () => {
    render(AsksView, { view: { kind: "shown", answer: asks } });
    expect(screen.getByText(content.count(3))).toBeTruthy();
    const root = screen.getByText("Claude asks to run as root on dabo").closest("li") as HTMLElement;
    expect(within(root).getByText(content.kinds.root_step)).toBeTruthy();
    expect(within(root).getByText(content.askedBy("Claude"))).toBeTruthy();
    expect(within(root).getByRole("link", { name: content.open }).getAttribute("href")).toBe("/machines/root-steps/rs_1");
    const approval = screen.getByText("Deploy the site").closest("li") as HTMLElement;
    expect(within(approval).getByRole("link", { name: content.open }).getAttribute("href")).toBe("/approvals#site-t-9");
  });

  it("approves a machine joining with the code it shows, right in the list", async () => {
    const oncode = vi.fn();
    render(AsksView, { view: { kind: "shown", answer: asks }, oncode });
    const join = screen.getByText("web-1 asks to join").closest("li") as HTMLElement;
    await userEvent.type(within(join).getByLabelText(content.code), "ABCD-EFGH");
    await userEvent.click(within(join).getByRole("button", { name: content.approve }));
    expect(oncode).toHaveBeenCalledWith("ABCD-EFGH");
  });

  it("says when nothing waits, and when part of the list could not be read", () => {
    render(AsksView, { view: { kind: "shown", answer: none } });
    expect(screen.getByText(content.empty.title)).toBeTruthy();
    expect(screen.getByText(content.unread)).toBeTruthy();
  });

  it("offers notifications while none of the person's devices is told, and only then", async () => {
    const onpage = vi.fn();
    const { unmount } = render(AsksView, { view: { kind: "shown", answer: asks, push: { available: true, public_key: "k", phones: 0 } }, onpage });
    await userEvent.click(screen.getByRole("button", { name: content.untold.action }));
    expect(onpage).toHaveBeenCalledWith("/notify");
    unmount();
    for (const push of [{ available: true, public_key: "k", phones: 1 }, { available: false, public_key: null, phones: 0 }, undefined]) {
      const { unmount: off } = render(AsksView, { view: { kind: "shown", answer: asks, push } });
      expect(screen.queryByText(content.untold.title)).toBeNull();
      off();
    }
  });

  it("has words for every refusal its endpoint declares, and a place in the navigation", async () => {
    for (const code of asksList.refusals) expect(content.refusals[code], code).toBeTruthy();
    const { meta } = await import("./meta.ts");
    expect(meta.label).toBe("Asks");
  });
});
