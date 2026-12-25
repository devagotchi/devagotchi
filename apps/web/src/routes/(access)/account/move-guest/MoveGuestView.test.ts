import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { identityMoveGuestConfirm, identityMoveGuestPreview } from "../../../../api/generated/identity.ts";
import MoveGuestView from "./MoveGuestView.svelte";
import { content } from "./content.ts";
import { clashing, expired, nameTaken, preview, receipt, unavailable } from "./fixtures.ts";

const confirmButton = () => screen.getByRole("button", { name: content.confirm });

describe("MoveGuestView", () => {
  it("says it is loading", () => {
    render(MoveGuestView, { view: { kind: "loading" } });
    expect(screen.getByRole("status").textContent).toBe(content.loading);
  });

  it("explains a refusal and offers its next page as a button", async () => {
    const onnext = vi.fn();
    render(MoveGuestView, { view: { kind: "refused", error: expired }, onnext });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(content.refusals.move_expired?.title);
    expect(alert.textContent).toContain(expired.message);
    await userEvent.click(within(alert).getByRole("button", { name: content.refusals.move_expired?.action }));
    expect(onnext).toHaveBeenCalledWith(expired.next);
  });

  it("reads out a next that is words, and offers to try again", async () => {
    const onretry = vi.fn();
    render(MoveGuestView, { view: { kind: "refused", error: unavailable }, onretry });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(unavailable.next);
    await userEvent.click(within(alert).getByRole("button", { name: content.retry }));
    expect(onretry).toHaveBeenCalledOnce();
  });

  it("shows what moves, in the engine's words and counts, and moves it with no clash to answer", async () => {
    const onconfirm = vi.fn();
    render(MoveGuestView, { view: { kind: "preview", preview }, onconfirm });
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(content.heading(preview.guest, preview.into));
    expect(screen.getByText(preview.message)).toBeTruthy();
    expect(screen.getByText(content.counts.machines(1))).toBeTruthy();
    expect(screen.getByText(content.offers.moves)).toBeTruthy();
    const machines = screen.getByRole("list", { name: content.machines });
    expect(machines.textContent).toContain(content.reachedAs("t3f9a2-office-pc"));
    expect(screen.getByRole("list", { name: content.apps }).textContent).toContain("Claude");
    expect(screen.queryByRole("radio")).toBeNull();
    await userEvent.click(confirmButton());
    expect(onconfirm).toHaveBeenCalledWith([]);
  });

  it("opens what stays behind in a popover", async () => {
    render(MoveGuestView, { view: { kind: "preview", preview } });
    await userEvent.click(screen.getByRole("button", { name: content.stays.label }));
    const panel = screen.getByRole("dialog", { name: content.stays.title });
    expect(within(panel).getAllByRole("listitem")).toHaveLength(content.stays.lines.length);
  });

  it("offers each clash only the engine's choices, chooses none, and holds the move until all are answered", async () => {
    const onconfirm = vi.fn();
    render(MoveGuestView, { view: { kind: "preview", preview: clashing }, onconfirm });
    const machine = screen.getByRole("group", { name: content.clashes.legend("machine", "web-1") });
    const board = screen.getByRole("group", { name: content.clashes.legend("board", "notes") });
    expect(within(machine).getAllByRole("radio").map((radio) => (radio as HTMLInputElement).value)).toEqual([
      "keep_yours",
      "keep_both",
    ]);
    expect(within(board).getAllByRole("radio").map((radio) => (radio as HTMLInputElement).value)).toEqual([
      "keep_yours",
      "rename",
      "keep_both",
    ]);
    expect(screen.getAllByRole("radio").some((radio) => (radio as HTMLInputElement).checked)).toBe(false);
    expect(confirmButton().hasAttribute("disabled")).toBe(true);
    expect(screen.getByText(content.clashes.remaining(2))).toBeTruthy();
    expect(within(machine).getByText(content.choices.keep_both.hint("machine", "t3f9a2-web-1"))).toBeTruthy();

    await userEvent.click(within(machine).getByRole("radio", { name: content.choices.keep_both.label }));
    await userEvent.click(within(board).getByRole("radio", { name: content.choices.rename.label }));
    // A rename is not an answer until it has a name.
    expect(confirmButton().hasAttribute("disabled")).toBe(true);
    await userEvent.type(within(board).getByRole("textbox", { name: content.clashes.renameLabel }), " notes-guest ");
    expect(confirmButton().hasAttribute("disabled")).toBe(false);
    expect(screen.queryByText(content.clashes.remaining(1))).toBeNull();

    await userEvent.click(confirmButton());
    expect(onconfirm).toHaveBeenCalledWith([
      { kind: "machine", name: "web-1", choice: "keep_both" },
      { kind: "board", name: "notes", choice: "rename", rename: "notes-guest" },
    ]);
  });

  it("is busy while it moves", () => {
    render(MoveGuestView, { view: { kind: "preview", preview, confirming: true } });
    expect(confirmButton().getAttribute("aria-busy")).toBe("true");
  });

  it("keeps the preview when the move is refused, with a way to load it again", async () => {
    const onretry = vi.fn();
    render(MoveGuestView, { view: { kind: "preview", preview: clashing, error: nameTaken }, onretry });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(content.refusals.name_taken?.title);
    expect(alert.textContent).toContain(nameTaken.message);
    // One group per clash (the page's folded help is a group of its own).
    expect(screen.getAllByRole("group").filter((group) => group.tagName === "FIELDSET")).toHaveLength(clashing.clashes.length);
    await userEvent.click(within(alert).getByRole("button", { name: content.reload }));
    expect(onretry).toHaveBeenCalledOnce();
  });

  it("shows the receipt: what moved, what stayed, and what each history recorded", () => {
    render(MoveGuestView, { view: { kind: "done", receipt } });
    const done = screen.getByRole("status");
    expect(done.textContent).toContain(content.done.title(receipt.into));
    expect(within(done).getByRole("link", { name: content.done.account }).getAttribute("href")).toBe(content.paths.account);
    expect(screen.getByText(content.counts.boards(2))).toBeTruthy();
    expect(screen.getByText(content.done.sessions(1))).toBeTruthy();
    expect(screen.getByRole("heading", { name: content.done.left })).toBeTruthy();
    const records = screen.getByRole("table", { name: content.done.records });
    expect(within(records).getAllByRole("row")).toHaveLength(receipt.records.length + 1);
    expect(records.textContent).toContain("account.merged");
  });

  it("has words for every refusal the two endpoints declare", () => {
    for (const code of [...identityMoveGuestPreview.refusals, ...identityMoveGuestConfirm.refusals]) {
      expect(content.refusals[code], code).toBeTruthy();
    }
  });
});
