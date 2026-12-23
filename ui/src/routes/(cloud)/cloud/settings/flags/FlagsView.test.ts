import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { flagsList, flagsSet } from "../../../../../api/generated/flags.ts";
import { sections } from "../../../sections.ts";
import { content as t } from "./content.ts";
import { flags, nearTheirDay, readOnly, untouched } from "./fixtures.ts";
import FlagsView from "./FlagsView.svelte";
import { ruleText, rulesText } from "./state.ts";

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

const card = (key: string) => {
  const heading = screen.getByRole("heading", { name: key, level: 3 });
  return heading.closest(".card") as HTMLElement;
};

describe("FlagsView", () => {
  it("shows every flag by kind, with its last day, what it ships with and what it is now, for you and signed out", () => {
    render(FlagsView, { view: { kind: "shown", answer: flags } });
    expect(screen.getByRole("heading", { name: t.groups.release.title, level: 2 })).toBeTruthy();
    expect(screen.getByRole("heading", { name: t.groups.ops.title, level: 2 })).toBeTruthy();
    const push = card("notify.push");
    expect(within(push).getByText(t.lastDay.ahead("2027-01-31", 39))).toBeTruthy();
    expect(within(push).getByText(t.facts.you)).toBeTruthy();
    expect(within(push).getByText(t.reasons.TARGETING_MATCH!)).toBeTruthy();
    expect(within(push).getByText(t.facts.signedOut)).toBeTruthy();
    expect(within(push).getByText(t.facts.shipped("main"))).toBeTruthy();
    const shipped = (text: string) => within(push).getByText((_, element) => element?.classList.contains("edition") === true && element.textContent?.replace(/\s+/g, " ").trim() === text);
    expect(shipped(`${t.editions.self_hosted} ${t.on}`)).toBeTruthy();
    expect(shipped(`${t.editions.hosted} ${t.off}`)).toBeTruthy();
    expect(within(push).getByText(t.facts.owner("notify"))).toBeTruthy();
    // Its rules in words, in order, and who changed them last.
    const rules = within(push).getByRole("region", { name: t.rules.list("notify.push") });
    expect(within(rules).getByText(`${t.conditions.role} support`)).toBeTruthy();
    expect(within(rules).getByText(`${t.conditions.plan} pro${t.rules.and}${t.conditions.host} ${t.hosts.custom}`)).toBeTruthy();
    expect(within(push).getByText(t.rules.changed("Jesse", t.time("2026-12-22T16:40:00Z")))).toBeTruthy();
  });

  it("marks a release flag near or past its last day plainly", () => {
    render(FlagsView, { view: { kind: "shown", answer: nearTheirDay } });
    expect(within(card("dns.untried_adapters")).getByText(t.lastDay.past("2026-12-21", -2))).toBeTruthy();
    expect(within(card("tenancy.own_domains")).getByText(t.lastDay.soon("2027-01-01", 9))).toBeTruthy();
    expect(screen.getByText(t.pastCount(1))).toBeTruthy();
    expect(screen.getByText(t.dueCount(1))).toBeTruthy();
  });

  it("adds a rule through the app's own confirm step, and only then sends it", async () => {
    const onset = vi.fn();
    render(FlagsView, { view: { kind: "shown", answer: flags }, onset });
    await userEvent.click(within(card("tenancy.own_domains")).getByRole("button", { name: t.rules.add }));
    const editor = screen.getByRole("dialog", { name: t.editor.addTitle("tenancy.own_domains") });
    await userEvent.click(within(editor).getByRole("button", { name: t.editor.addCondition }));
    await userEvent.type(within(editor).getByRole("textbox", { name: t.editor.value(1) }), "support");
    await userEvent.selectOptions(within(editor).getByRole("combobox", { name: t.editor.then }), "true");
    await userEvent.click(within(editor).getByRole("button", { name: t.editor.next }));
    expect(onset).not.toHaveBeenCalled();
    const confirm = screen.getByRole("dialog", { name: t.confirm.title("tenancy.own_domains") });
    expect(within(confirm).getByText(`1. ${ruleText({ when: [{ role: "support" }], value: true })}`)).toBeTruthy();
    await userEvent.click(within(confirm).getByRole("button", { name: t.confirm.confirm }));
    expect(onset).toHaveBeenCalledWith("tenancy.own_domains", [{ when: [{ role: "support" }], value: true }]);
  });

  it("asks before a rule is removed, moved or every rule put back as it ships", async () => {
    const onset = vi.fn();
    render(FlagsView, { view: { kind: "shown", answer: flags }, onset });
    const push = card("notify.push");
    await userEvent.click(within(push).getByRole("button", { name: t.rules.removeLabel(1) }));
    const confirm = screen.getByRole("dialog", { name: t.confirm.removeTitle(1, "notify.push") });
    await userEvent.click(within(confirm).getByRole("button", { name: t.confirm.cancel }));
    expect(onset).not.toHaveBeenCalled();
    await userEvent.click(within(push).getByRole("button", { name: t.rules.downLabel(1) }));
    await userEvent.click(within(screen.getByRole("dialog", { name: t.confirm.title("notify.push") })).getByRole("button", { name: t.confirm.confirm }));
    expect(onset).toHaveBeenLastCalledWith("notify.push", [flags.flags[1]!.rules[1], flags.flags[1]!.rules[0]]);
    await userEvent.click(within(push).getByRole("button", { name: t.rules.reset }));
    await userEvent.click(within(screen.getByRole("dialog", { name: t.confirm.resetTitle("notify.push") })).getByRole("button", { name: t.confirm.confirm }));
    expect(onset).toHaveBeenLastCalledWith("notify.push", []);
  });

  it("offers no change to someone who may only read, and none here to the sign-up rule, which leads to Sign-ups", () => {
    render(FlagsView, { view: { kind: "shown", answer: readOnly } });
    expect(screen.getByText(t.viewOnly.title)).toBeTruthy();
    expect(screen.queryByRole("button", { name: t.rules.add })).toBeNull();
    expect(screen.queryByRole("button", { name: t.rules.reset })).toBeNull();
  });

  it("leads the sign-up rule to its own page, and offers no change to it here", () => {
    render(FlagsView, { view: { kind: "shown", answer: flags } });
    const signUp = card("tenancy.sign_up");
    expect(within(signUp).getByRole("link", { name: t.rules.homeLink }).getAttribute("href")).toBe("/cloud/signups/waiting#sign-up");
    expect(within(signUp).queryByRole("button", { name: t.rules.add })).toBeNull();
    expect(within(signUp).getAllByText(t.words.waiting_list!).length).toBeGreaterThan(0);
  });

  it("lists the latest changes with who and when, and says when there are none", () => {
    const { unmount } = render(FlagsView, { view: { kind: "shown", answer: flags } });
    const history = screen.getByRole("list", { name: t.history.label });
    expect(within(history).getAllByRole("listitem")).toHaveLength(4);
    expect(within(history).getByText(t.history.reset("notify.push"))).toBeTruthy();
    expect(within(history).getAllByText(`${t.history.by("Jesse", true)} · ${t.time("2026-12-22T16:40:00Z")}`)).toHaveLength(1);
    unmount();
    render(FlagsView, { view: { kind: "shown", answer: untouched } });
    expect(screen.getByText(t.history.empty)).toBeTruthy();
  });

  it("writes the rules compared before a change, one numbered line each", () => {
    expect(rulesText([])).toBe("");
    expect(rulesText(flags.flags[1]!.rules).split("\n")).toHaveLength(2);
  });

  it("is Settings' Flags page, open to service:read, with words for every refusal its endpoints declare", () => {
    const page = sections.find((section) => section.folder === "settings")?.pages.find((each) => each.folder === "flags");
    expect(page?.href).toBe("/cloud/settings/flags");
    expect(page?.access).toBe("service:read");
    for (const code of [...flagsList.refusals, ...flagsSet.refusals]) expect(t.refusals[code], code).toBeTruthy();
  });
});
