import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import {
  tenancyAddressGet,
  tenancyDomainAdd,
  tenancyDomainCheck,
  tenancyDomainRemove,
  tenancyDomainSet,
  tenancyUsernameTake,
} from "../../../../api/generated/tenancy.ts";
import AddressView from "./AddressView.svelte";
import { content } from "./content.ts";
import { done, free, inTheWay, invalidDomain, notYet, open, pending, signIn, unavailable } from "./fixtures.ts";

describe("AddressView", () => {
  it("says it is loading", () => {
    render(AddressView, { view: { kind: "loading" } });
    expect(screen.getByRole("status").textContent).toBe(content.loading);
  });

  it("sends a signed-out person to sign in, and offers to try again when the hub did not answer", async () => {
    const onnext = vi.fn();
    const { unmount } = render(AddressView, { view: { kind: "refused", error: signIn }, onnext });
    await userEvent.click(within(screen.getByRole("alert")).getByRole("button", { name: content.refusals.sign_in_required?.action }));
    expect(onnext).toHaveBeenCalledWith(signIn.next);
    unmount();
    const onretry = vi.fn();
    render(AddressView, { view: { kind: "refused", error: unavailable }, onretry });
    await userEvent.click(within(screen.getByRole("alert")).getByRole("button", { name: content.retry }));
    expect(onretry).toHaveBeenCalledOnce();
  });

  it("lists every address an AI app connects to, each with a copy button", () => {
    render(AddressView, { view: { kind: "ready", address: done } });
    const list = screen.getByRole("list", { name: content.connect.title });
    expect(within(list).getAllByRole("listitem")).toHaveLength(3);
    expect(list.textContent).toContain("https://spare-domain.com/mcp");
    expect(list.textContent).toContain(content.kinds.custom);
    expect(within(list).getAllByRole("button", { name: content.copy })).toHaveLength(3);
  });

  it("offers a free space the plans, and no form", async () => {
    const onnext = vi.fn();
    render(AddressView, { view: { kind: "ready", address: free }, onnext });
    expect(screen.getByText(content.domains.paid)).toBeTruthy();
    expect(screen.queryByLabelText(content.domains.label)).toBeNull();
    const plans = screen.getAllByRole("button", { name: content.domains.plans });
    expect(plans).toHaveLength(2);
    await userEvent.click(plans[1] as HTMLElement);
    expect(onnext).toHaveBeenCalledWith("/pricing");
  });

  it("says plainly when a domain of one's own is not available here yet, with no form", () => {
    render(AddressView, { view: { kind: "ready", address: notYet } });
    expect(screen.getByText(content.domains.notAvailable)).toBeTruthy();
    expect(screen.queryByLabelText(content.domains.label)).toBeNull();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("shows no part of a domain of one's own while the one answer has it off", () => {
    render(AddressView, { view: { kind: "ready", address: open }, ownDomains: false });
    expect(screen.queryByText(content.domains.title)).toBeNull();
    expect(screen.queryByLabelText(content.domains.label)).toBeNull();
    expect(screen.queryByText(content.domains.notAvailable)).toBeNull();
  });

  it("adds a domain and takes a username from their forms", async () => {
    const onadd = vi.fn();
    const ontake = vi.fn();
    render(AddressView, { view: { kind: "ready", address: open }, onadd, ontake });
    await userEvent.type(screen.getByLabelText(content.domains.label), " spare-domain.com ");
    await userEvent.click(screen.getByRole("button", { name: content.domains.add }));
    expect(onadd).toHaveBeenCalledWith("spare-domain.com");
    await userEvent.type(screen.getByLabelText(content.username.label), "sam");
    await userEvent.selectOptions(screen.getByLabelText(content.username.suffix), "hub.example.org");
    await userEvent.click(screen.getByRole("button", { name: content.username.take }));
    expect(ontake).toHaveBeenCalledWith("sam", "hub.example.org");
  });

  it("says why a domain was refused beside its form", () => {
    render(AddressView, { view: { kind: "ready", address: open, error: invalidDomain, on: "add" } });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(content.refusals.invalid_domain?.title);
    expect(alert.textContent).toContain(invalidDomain.message);
  });

  it("shows the two records step by step, each with its state and what DNS answered, and checks", async () => {
    const oncheck = vi.fn();
    const onremove = vi.fn();
    render(AddressView, { view: { kind: "ready", address: pending }, oncheck, onremove });
    const records = screen.getByRole("list", { name: content.domains.step1 });
    const [txt, a] = within(records).getAllByRole("listitem") as [HTMLElement, HTMLElement];
    expect(txt.textContent).toContain("_hub-verify.spare-domain.com");
    expect(txt.textContent).toContain(content.states.missing);
    expect(a.textContent).toContain("203.0.113.7");
    expect(a.textContent).toContain(content.states.wrong);
    expect(a.textContent).toContain(content.record.found(["198.51.100.4"]));
    expect(within(records).getAllByRole("button", { name: content.copy })).toHaveLength(4);
    expect(screen.getByText(pending.domains.domains[0]?.message as string)).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.domains.check }));
    expect(oncheck).toHaveBeenCalledWith("spare-domain.com");
    await userEvent.click(screen.getByRole("button", { name: content.domains.remove }));
    expect(onremove).toHaveBeenCalledWith("spare-domain.com");
  });

  it("sets the records through the space's connection, and replaces what is there only when asked", async () => {
    const onset = vi.fn();
    const { rerender } = render(AddressView, { view: { kind: "ready", address: pending }, onset });
    await userEvent.click(screen.getByRole("button", { name: content.domains.set("cf") }));
    expect(onset).toHaveBeenLastCalledWith("spare-domain.com", "cf", false);
    await rerender({ view: { kind: "ready", address: pending, error: inTheWay, on: "spare-domain.com" }, onset });
    expect(screen.getByRole("alert").textContent).toContain(content.refusals.records_in_the_way?.title);
    await userEvent.click(screen.getByRole("button", { name: content.domains.replaceRecords }));
    expect(onset).toHaveBeenLastCalledWith("spare-domain.com", "cf", true);
  });

  it("says a live domain opens the space, and offers another in its place", async () => {
    const onadd = vi.fn();
    render(AddressView, { view: { kind: "ready", address: done }, onadd });
    expect(screen.getAllByText(content.domains.live).length).toBeGreaterThan(0);
    expect(screen.getByText(content.domains.liveNote("spare-domain.com"))).toBeTruthy();
    expect(screen.getByText(content.username.held("sam.hub.example.net"))).toBeTruthy();
    await userEvent.type(screen.getByLabelText(content.domains.replaceLabel("spare-domain.com")), "new-domain.com");
    await userEvent.click(screen.getByRole("button", { name: content.domains.replace }));
    expect(onadd).toHaveBeenCalledWith("new-domain.com", "spare-domain.com");
  });

  it("shows a change running", () => {
    render(AddressView, { view: { kind: "ready", address: pending, busy: "check:spare-domain.com" } });
    const check = screen.getByRole("button", { name: content.domains.check });
    expect(check.getAttribute("aria-busy")).toBe("true");
  });

  it("has words for every refusal the endpoints declare", () => {
    const endpoints = [
      tenancyAddressGet,
      tenancyUsernameTake,
      tenancyDomainAdd,
      tenancyDomainCheck,
      tenancyDomainSet,
      tenancyDomainRemove,
    ];
    for (const code of endpoints.flatMap((endpoint) => endpoint.refusals)) {
      expect(content.refusals[code], code).toBeTruthy();
    }
  });

  it("names no product in its words", () => {
    const words = JSON.stringify(content, (_, value) => (typeof value === "function" ? String(value) : value));
    expect(words.toLowerCase()).not.toMatch(/devagotchi|shippin/);
  });
});
