import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { feedbackGet } from "../../../api/generated/feedback.ts";
import FeedbackView from "./FeedbackView.svelte";
import { content } from "./content.ts";
import { email, form, github, nowhere, signedOut, unavailable } from "./fixtures.ts";
import { meta } from "./meta.ts";
import { MOST_CHARS, sendTo } from "./send.ts";

const WORDS = "The PDF tool timed out on a 40 MB file.";

describe("FeedbackView", () => {
  it("says it is getting the summary", () => {
    render(FeedbackView, { view: { kind: "loading" } });
    expect(screen.getByRole("status").textContent).toBe(content.loading);
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(content.title);
  });

  it("starts from the hub's title and summary, every part editable, and says where it goes", () => {
    render(FeedbackView, { view: { kind: "ready", draft: github } });
    expect((screen.getByLabelText(content.fields.title) as HTMLInputElement).value).toBe(github.title);
    expect((screen.getByLabelText(content.fields.summary) as HTMLTextAreaElement).value).toBe(github.summary);
    expect((screen.getByLabelText(content.fields.words) as HTMLTextAreaElement).value).toBe("");
    expect(screen.getByText(content.goes.github(github.address ?? ""), { exact: false })).toBeTruthy();
    expect(screen.getByText(content.sendsNothing, { exact: false })).toBeTruthy();
  });

  it("opens a new GitHub issue with the person's words and the edited summary, and nothing else", async () => {
    const onsend = vi.fn();
    render(FeedbackView, { view: { kind: "ready", draft: github }, onsend });
    await userEvent.type(screen.getByLabelText(content.fields.words), WORDS);
    const summary = screen.getByLabelText(content.fields.summary);
    await userEvent.clear(summary);
    await userEvent.type(summary, "Hub: kept short");
    await userEvent.click(screen.getByRole("button", { name: content.send.github }));
    expect(onsend).toHaveBeenCalledTimes(1);
    const url = new URL(onsend.mock.calls[0]?.[0] as string);
    expect(`${url.origin}${url.pathname}`).toBe(github.address);
    expect(url.searchParams.get("title")).toBe(github.title);
    expect(url.searchParams.get("body")).toBe(`${WORDS}\n\n---\nHub: kept short`);
    expect(onsend.mock.calls[0]?.[0]).not.toContain("main-9e38f47");
  });

  it("writes an email to the owner's address", async () => {
    const onsend = vi.fn();
    render(FeedbackView, { view: { kind: "ready", draft: email }, onsend });
    await userEvent.type(screen.getByLabelText(content.fields.words), WORDS);
    await userEvent.click(screen.getByRole("button", { name: content.send.email }));
    const sent = onsend.mock.calls[0]?.[0] as string;
    expect(sent.startsWith("mailto:hub@example.com?subject=")).toBe(true);
    expect(decodeURIComponent(sent)).toContain(WORDS);
  });

  it("opens a web form as it is and offers the text to copy", async () => {
    const onsend = vi.fn();
    const oncopy = vi.fn();
    render(FeedbackView, { view: { kind: "ready", draft: form }, onsend, oncopy });
    await userEvent.type(screen.getByLabelText(content.fields.words), WORDS);
    await userEvent.click(screen.getByRole("button", { name: content.send.web }));
    expect(onsend).toHaveBeenCalledWith(form.address);
    await userEvent.click(screen.getByRole("button", { name: content.copy }));
    expect(oncopy.mock.calls[0]?.[0]).toContain(WORDS);
    expect(screen.getByRole("button", { name: content.copied })).toBeTruthy();
  });

  it("says when there is nowhere to send, and still lets the person copy what they wrote", async () => {
    const oncopy = vi.fn();
    render(FeedbackView, { view: { kind: "ready", draft: nowhere }, oncopy });
    expect(screen.getByText(content.noAddress.title)).toBeTruthy();
    expect(screen.queryByRole("button", { name: content.send.web })).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: content.copy }));
    expect(oncopy).toHaveBeenCalledTimes(1);
  });

  it("does not send without a title", async () => {
    const onsend = vi.fn();
    render(FeedbackView, { view: { kind: "ready", draft: github }, onsend });
    await userEvent.clear(screen.getByLabelText(content.fields.title));
    expect((screen.getByRole("button", { name: content.send.github }) as HTMLButtonElement).disabled).toBe(true);
    expect(onsend).not.toHaveBeenCalled();
  });

  it("names a refusal and does its next: sign in, or try again", async () => {
    const onnext = vi.fn();
    render(FeedbackView, { view: { kind: "refused", error: signedOut }, onnext });
    await userEvent.click(screen.getByRole("button", { name: content.refusals.sign_in_required?.action ?? "" }));
    expect(onnext).toHaveBeenCalledWith(signedOut.next);
    const onretry = vi.fn();
    render(FeedbackView, { view: { kind: "refused", error: unavailable }, onretry });
    await userEvent.click(screen.getByRole("button", { name: content.refusals.unavailable?.action ?? "" }));
    expect(onretry).toHaveBeenCalled();
  });

  it("has words for every refusal the endpoint declares, and only those", () => {
    expect(Object.keys(content.refusals).sort()).toEqual([...feedbackGet.refusals].sort());
  });

  it("is the page the tool give_feedback hands over, and its own place in the navigation", () => {
    expect(feedbackGet.ai).toMatchObject({ kind: "tool", tool: "give_feedback", effect: "read" });
    expect(content.paths.here).toBe("/feedback");
    expect(meta.tabs).toEqual({});
  });
});

describe("sendTo", () => {
  it("carries at most so much text in an address", () => {
    const url = sendTo(github, "t", "x".repeat(MOST_CHARS * 2)) ?? "";
    expect(new URL(url).searchParams.get("body")?.length).toBe(MOST_CHARS);
    expect(sendTo(nowhere, "t", "b")).toBeNull();
  });
});
