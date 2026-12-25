import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { ApiError } from "../../../../api/call.ts";
import { agenticffTicketChange, agenticffTicketGet, agenticffTicketNote, type TicketAnswer } from "../../../../api/generated/agenticff.ts";
import { content } from "./content.ts";
import { approval, assigned, closed, fresh, justClosed, lapsed, NOW, readOnly, working } from "./fixtures.ts";
import { actionsOf, noteOf, undoLeft } from "./state.ts";
import TicketView from "./TicketView.svelte";
import source from "./TicketView.svelte?raw";

const shown = (answer: TicketAnswer = working, extra: Record<string, unknown> = {}) => ({
  view: { kind: "shown" as const, answer },
  now: NOW,
  project: answer.project,
  id: answer.ticket.card.id,
  ...extra,
});
const words = (element: Element | null | undefined) => element?.textContent?.replace(/\s+/g, " ").trim() ?? "";

describe("TicketView", () => {
  it("says it is reading the ticket, with the way back to its board", () => {
    render(TicketView, { view: { kind: "loading" }, now: NOW, project: "shop", id: "shop-12" });
    expect(screen.getByRole("status").textContent).toBe(content.loading);
    expect(screen.getByRole("link", { name: content.back }).getAttribute("href")).toBe("/agenticff/board?project=shop");
  });

  it("states the ticket: its number, state, priority, kind, title and labels", () => {
    render(TicketView, shown());
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Checkout page loads twice");
    const head = screen.getByRole("heading", { level: 1 }).parentElement;
    for (const part of [content.ticketId("shop-12"), content.states.in_progress, content.priority(0), content.kinds.bug, "checkout", "frontend"]) {
      expect(words(head), part).toContain(part as string);
    }
  });

  it("gives the facts: who holds it and how recently heard, where it runs, who made it, how often seen", () => {
    render(TicketView, shown());
    const facts = screen.getByRole("heading", { name: content.facts.label }).closest(".card") as HTMLElement;
    const text = words(facts);
    expect(text).toContain(`${content.facts.holder} claude ${content.facts.live("12 s ago")}`);
    expect(text).toContain(`${content.facts.assignee} ${content.facts.nobody}`);
    expect(text).toContain("dabo · prod · github.com/sam/shop");
    expect(text).toContain(content.facts.createdBy("sam", "3 h ago"));
    expect(text).toContain(content.facts.seenTimes(3));
    expect(within(facts).getByRole("link", { name: "#shop-1" }).getAttribute("href")).toBe("/agenticff/ticket?project=shop&id=shop-1");
  });

  it("says plainly when its holder stopped answering", () => {
    render(TicketView, shown(lapsed));
    expect(screen.getByText(content.facts.lapsed("14 min ago"))).toBeTruthy();
  });

  it("shows the description as plain text, its line breaks kept, nothing in it run as markup", () => {
    const { container } = render(TicketView, shown());
    const description = container.querySelector("[data-description]") as HTMLElement;
    expect(description.textContent).toBe(working.ticket.description);
    expect(description.textContent).toContain("\n\nTo see it:\n1.");
    expect(description.querySelector("b")).toBeNull();
    expect(description.classList.contains("text")).toBe(true);
    expect(source).toMatch(/\.text \{[^}]*white-space: pre-wrap;/);
  });

  it("shows an approval's what, why and how to undo it, and where to answer it", async () => {
    const onpage = vi.fn();
    render(TicketView, shown(approval, { onpage }));
    const card = screen.getByRole("heading", { name: content.approval.title }).closest(".card") as HTMLElement;
    expect(words(card)).toContain(`${content.approval.what} Deploy shop@4f2a to production`);
    expect(words(card)).toContain(`${content.approval.why} The checkout fix is tested and ready.`);
    expect(words(card)).toContain(`${content.approval.undo} Deploy shop@9c1e again.`);
    await userEvent.click(within(card).getByRole("button", { name: content.approval.answer }));
    expect(onpage).toHaveBeenCalledWith(content.paths.approvals);
  });

  it("links the tickets it waits on, those waiting on it and its parts, each opening that ticket", () => {
    render(TicketView, shown());
    expect(screen.queryByRole("list", { name: content.links.dependsOn })).toBeNull();
    const waiting = screen.getByRole("list", { name: content.links.dependents });
    const links = within(waiting).getAllByRole("link");
    expect(links.map((link) => link.dataset.link)).toEqual(["shop-16", "shop-17"]);
    expect(words(links[1])).toBe(`#shop-17 Refunds from the admin page ${content.states.blocked}`);
    expect(links[0]?.getAttribute("href")).toBe("/agenticff/ticket?project=shop&id=shop-16");
    const parts = screen.getByRole("list", { name: content.links.children });
    expect(words(within(parts).getByRole("link"))).toBe(`#shop-22 Keep the coupon across a reload ${content.states.closed}`);
    render(TicketView, shown(approval));
    expect(within(screen.getByRole("list", { name: content.links.dependsOn })).getByRole("link").getAttribute("href")).toBe("/agenticff/ticket?project=shop&id=shop-12");
  });

  it("threads the notes oldest first: author, kind, whom it is for, when, and the words", () => {
    render(TicketView, shown());
    const notes = within(screen.getByRole("list", { name: content.notes.label })).getAllByRole("listitem");
    expect(notes.map((note) => note.querySelector("[data-seq]")?.getAttribute("data-seq"))).toEqual(["4101", "4120", "4133"]);
    expect(words(notes[1])).toBe(`sam ${content.notes.kinds.question} ${content.notes.to("claude")} 25 min ago Does this also explain the lost coupons?`);
    expect(words(notes[0])).not.toContain("→");
    expect(notes[2]?.querySelector(".text")?.textContent).toBe("Yes. The fix is ready;\ncodex, please run the checkout tests.");
  });

  it("sends a note with its kind and whom it is for, then clears for the next", async () => {
    const onnote = vi.fn().mockResolvedValue(true);
    render(TicketView, shown(working, { onnote }));
    await userEvent.selectOptions(screen.getByRole("combobox", { name: content.composer.kind }), "question");
    await userEvent.type(screen.getByRole("textbox", { name: content.composer.to }), " codex ");
    const body = screen.getByRole("textbox", { name: content.composer.body });
    await userEvent.type(body, "Did the tests pass?");
    await userEvent.click(screen.getByRole("button", { name: content.composer.send }));
    expect(onnote).toHaveBeenCalledWith({ kind: "question", to: " codex ", body: "Did the tests pass?" });
    expect((body as HTMLTextAreaElement).value).toBe("");
    expect(noteOf("shop", "shop-12", { kind: "question", to: " codex ", body: " Did the tests pass? " })).toEqual({
      project: "shop",
      id: "shop-12",
      kind: "question",
      to: "codex",
      body: "Did the tests pass?",
    });
    expect(noteOf("shop", "shop-12", { kind: "note", to: "  ", body: "x" }).to).toBeNull();
  });

  it("keeps what was typed when the note is refused, and says why in the hub's words", async () => {
    const onnote = vi.fn().mockResolvedValue(false);
    const { rerender } = render(TicketView, shown(working, { onnote }));
    const body = screen.getByRole("textbox", { name: content.composer.body });
    await userEvent.type(body, "Hello");
    await userEvent.click(screen.getByRole("button", { name: content.composer.send }));
    expect((body as HTMLTextAreaElement).value).toBe("Hello");
    await rerender({ outcome: { kind: "refused", doing: "note", error: new ApiError("not_permitted", "Only people on this board write on it.", undefined, 403) } });
    expect(screen.getByRole("alert").textContent).toContain(content.refusals.not_permitted);
    expect(screen.getByRole("alert").textContent).toContain("Only people on this board write on it.");
  });

  it("asks for words before sending an empty note", async () => {
    const onnote = vi.fn();
    render(TicketView, shown(working, { onnote }));
    await userEvent.click(screen.getByRole("button", { name: content.composer.send }));
    expect(onnote).not.toHaveBeenCalled();
    expect(screen.getByText(content.composer.bodyMissing)).toBeTruthy();
  });

  it("offers assign to me and close on an open ticket, unassign once assigned", async () => {
    const onchange = vi.fn();
    const { unmount } = render(TicketView, shown(working, { onchange }));
    const group = screen.getByRole("group", { name: content.actions.label });
    expect(within(group).getAllByRole("button").map((button) => button.textContent?.trim())).toEqual([content.actions.assign_me, content.actions.close]);
    await userEvent.click(within(group).getByRole("button", { name: content.actions.assign_me }));
    await userEvent.click(within(group).getByRole("button", { name: content.actions.close }));
    expect(onchange.mock.calls).toEqual([["assign_me"], ["close"]]);
    unmount();
    render(TicketView, shown(assigned, { onchange }));
    await userEvent.click(screen.getByRole("button", { name: content.actions.unassign }));
    expect(onchange).toHaveBeenLastCalledWith("unassign");
  });

  it("after a close, offers undo for as long as the hub allows, counting down, then reopen", async () => {
    const onchange = vi.fn();
    const { rerender } = render(TicketView, shown(justClosed, { onchange }));
    expect(screen.getByText(content.actions.closed)).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.actions.undo_close(8) }));
    expect(onchange).toHaveBeenCalledWith("undo_close");
    await rerender({ now: NOW + 5_500 });
    expect(screen.getByRole("button", { name: content.actions.undo_close(3) })).toBeTruthy();
    await rerender({ now: NOW + 8_000 });
    expect(screen.queryByRole("button", { name: /Undo/ })).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: content.actions.reopen }));
    expect(onchange).toHaveBeenLastCalledWith("reopen");
    expect(undoLeft(justClosed, NOW + 7_001)).toBe(1);
    expect(actionsOf(closed, NOW)).toEqual(["reopen"]);
  });

  it("holds every action while one is under way", () => {
    render(TicketView, shown(working, { busy: "close" }));
    const group = screen.getByRole("group", { name: content.actions.label });
    for (const button of within(group).getAllByRole("button")) expect((button as HTMLButtonElement).disabled).toBe(true);
    expect(within(group).getByRole("button", { name: content.actions.close }).getAttribute("aria-busy")).toBe("true");
  });

  it("offers nothing to change, and no composer, to someone who may only read", () => {
    render(TicketView, shown(readOnly));
    expect(screen.queryByRole("group", { name: content.actions.label })).toBeNull();
    expect(screen.queryByRole("button", { name: content.composer.send })).toBeNull();
    expect(screen.getByText(content.actions.readOnly)).toBeTruthy();
    expect(actionsOf(readOnly, NOW)).toEqual([]);
  });

  it("says when it changed under the person, and when the hub refused a change", async () => {
    const { rerender } = render(TicketView, shown(assigned, { outcome: { kind: "conflict" } }));
    expect(screen.getByRole("alert").textContent).toContain(content.conflict.title);
    await rerender({ outcome: { kind: "refused", doing: "change", error: new ApiError("held", "claude is working on it.", undefined, 409) } });
    expect(screen.getByRole("alert").textContent).toContain(content.refusals.held);
    expect(screen.getByRole("alert").textContent).toContain("claude is working on it.");
  });

  it("keeps what happened one step away, newest first, in the person's words", async () => {
    const { container } = render(TicketView, shown());
    const details = container.querySelector("details") as HTMLDetailsElement;
    expect(details.open).toBe(false);
    expect(words(details.querySelector("summary"))).toBe(`${content.events.title} ${content.events.count(5)}`);
    await userEvent.click(screen.getByText(content.events.title));
    const events = within(screen.getByRole("list", { name: content.events.label })).getAllByRole("listitem");
    expect(words(events[0])).toBe(`claude ${content.events.actions.heartbeat} 12 s ago`);
    expect(words(events[3])).toBe(`claude ${content.events.actions.claim} 50 min ago`);
  });

  it("teaches an empty ticket's notes and history", () => {
    render(TicketView, shown(fresh));
    expect(screen.getByText(content.notes.empty)).toBeTruthy();
    expect(screen.getByText(content.description.none)).toBeTruthy();
    expect(screen.queryByRole("heading", { name: content.links.title })).toBeNull();
  });

  it("asks which ticket when the address names none, and says why it could not read one", async () => {
    const onpage = vi.fn();
    const onretry = vi.fn();
    let drawn = render(TicketView, { view: { kind: "missing" }, now: NOW, onpage });
    await userEvent.click(screen.getByRole("button", { name: content.missing.action }));
    expect(onpage).toHaveBeenLastCalledWith(content.paths.projects);
    drawn.unmount();
    const refused = (code: string) => ({ view: { kind: "refused" as const, error: new ApiError(code, `The hub said ${code}.`, undefined, 400) }, now: NOW, project: "shop", id: "shop-12", onpage, onretry });
    drawn = render(TicketView, refused("sign_in_required"));
    await userEvent.click(screen.getByRole("button", { name: content.signIn }));
    expect(onpage).toHaveBeenLastCalledWith("/auth/login?return_to=%2Fagenticff%2Fticket%3Fproject%3Dshop%26id%3Dshop-12");
    drawn.unmount();
    drawn = render(TicketView, refused("unknown_ticket"));
    expect(screen.getByRole("alert").textContent).toContain(content.refusals.unknown_ticket);
    await userEvent.click(within(screen.getByRole("alert")).getByRole("button", { name: content.back }));
    expect(onpage).toHaveBeenLastCalledWith("/agenticff/board?project=shop");
    drawn.unmount();
    render(TicketView, refused("issuer_unavailable"));
    await userEvent.click(screen.getByRole("button", { name: content.retry }));
    expect(onretry).toHaveBeenCalledOnce();
  });

  it("has words for every refusal its endpoints declare, and never names the product", () => {
    for (const endpoint of [agenticffTicketGet, agenticffTicketNote, agenticffTicketChange]) {
      for (const code of endpoint.refusals) expect(content.refusals[code], `${endpoint.name}: ${code}`).toBeTruthy();
    }
    const { container } = render(TicketView, shown(approval));
    expect(container.textContent).not.toMatch(/devagotchi|agenticff/i);
  });
});
