import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { feedbackRequestAnswer, feedbackRequestClose, feedbackRequestsList } from "../../../../../api/generated/feedback.ts";
import RequestsView from "./RequestsView.svelte";
import { content } from "./content.ts";
import { fixtures } from "./fixtures.ts";
import { waiting, writeTo } from "./state.ts";

describe("RequestsView", () => {
  it("lists the waiting requests, the longest waiting first, with who asked and what they wrote", () => {
    render(RequestsView, { view: { kind: "shown", requests: fixtures.some } });
    const open = within(screen.getByRole("region", { name: content.waiting.title }));
    const names = open.getAllByRole("heading", { level: 3 }).map((heading) => heading.textContent);
    expect(names).toEqual(["Ada Lovelace", "Grace Hopper"]);
    expect(open.getByText(content.kinds.managed as string)).toBeTruthy();
    expect(open.getByText("Analytical Engines")).toBeTruthy();
    expect(open.getByText(/Where do I start\?/)).toBeTruthy();
    expect(screen.getByText(content.waitingBadge(2))).toBeTruthy();
  });

  it("answers a request by email, or only notes it when unticked", async () => {
    const onanswer = vi.fn();
    render(RequestsView, { view: { kind: "shown", requests: fixtures.some }, onanswer });
    const [ada] = screen.getAllByLabelText(content.answer.label);
    await userEvent.type(ada!, "Happy to help.");
    await userEvent.click(screen.getByRole("button", { name: content.answer.submitLabel("Ada Lovelace") }));
    expect(onanswer).toHaveBeenCalledWith(fixtures.waitingId, { reply: "Happy to help.", mail: true });
    const [byMail] = screen.getAllByLabelText(content.answer.byMail);
    await userEvent.click(byMail!);
    await userEvent.click(screen.getByRole("button", { name: content.answer.submitLabel("Ada Lovelace") }));
    expect(onanswer).toHaveBeenLastCalledWith(fixtures.waitingId, { reply: "Happy to help.", mail: false });
  });

  it("closes a request without an answer", async () => {
    const onclose = vi.fn();
    render(RequestsView, { view: { kind: "shown", requests: fixtures.some }, onclose });
    await userEvent.click(screen.getByRole("button", { name: content.answer.closeLabel("Grace Hopper") }));
    expect(onclose).toHaveBeenCalledWith("req_00000000000000a3");
  });

  it("offers no email when the service sends none, and says so", async () => {
    const onanswer = vi.fn();
    render(RequestsView, { view: { kind: "shown", requests: fixtures.noMail }, onanswer });
    expect(screen.getByText(content.mail.off.title)).toBeTruthy();
    expect(screen.queryAllByLabelText(content.answer.byMail)).toHaveLength(0);
    const [ada] = screen.getAllByLabelText(content.answer.label);
    await userEvent.type(ada!, "Written from my own mail.");
    await userEvent.click(screen.getByRole("button", { name: content.answer.submitLabel("Ada Lovelace") }));
    expect(onanswer).toHaveBeenCalledWith(fixtures.waitingId, { reply: "Written from my own mail.", mail: false });
  });

  it("shows what was answered and closed, by whom", () => {
    render(RequestsView, { view: { kind: "shown", requests: fixtures.some } });
    const done = within(screen.getByRole("region", { name: content.settled.title }));
    expect(done.getByText(/add the address in Cursor/)).toBeTruthy();
    expect(done.getByText(/^Katherine answered by email/)).toBeTruthy();
    expect(done.getByText(/^Katherine closed it/)).toBeTruthy();
  });

  it("lets staff without requests:answer only read", () => {
    render(RequestsView, { view: { kind: "shown", requests: fixtures.readOnly } });
    expect(screen.getByText(content.readOnly)).toBeTruthy();
    expect(screen.queryAllByLabelText(content.answer.label)).toHaveLength(0);
    expect(screen.queryAllByRole("button", { name: /^Close without answering/ })).toHaveLength(0);
  });

  it("says when nothing is waiting", () => {
    render(RequestsView, { view: { kind: "shown", requests: fixtures.empty } });
    expect(screen.getByText(content.waiting.empty.title)).toBeTruthy();
    expect(screen.getByText(content.noneWaiting)).toBeTruthy();
  });

  it("writes to a visitor at the address they gave", () => {
    const [ada] = waiting(fixtures.some.requests);
    expect(writeTo(ada!, content.writeSubject)).toBe("mailto:ada@example.org?subject=Your%20request");
  });

  it("has words for every refusal and every kind the requests' endpoints declare", () => {
    for (const endpoint of [feedbackRequestsList, feedbackRequestAnswer, feedbackRequestClose]) {
      for (const code of endpoint.refusals) expect(content.refusals[code], code).toBeTruthy();
    }
    for (const kind of ["setup", "managed", "own_server", "question"]) expect(content.kinds[kind], kind).toBeTruthy();
  });
});
