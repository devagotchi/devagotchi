import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { ApiError } from "../../../../../api/call.ts";
import { hostsAdd, hostsCheck, hostsList, hostsRemove } from "../../../../../api/generated/hosts.ts";
import { domains as t } from "./content.ts";
import words from "./content.ts?raw";
import DomainsView from "./DomainsView.svelte";
import { IPV4, added, addressOnly, listed, staffSees } from "./fixtures.ts";
import { addOf, provenParts, removable } from "./state.ts";

// jsdom has no showModal(): open and close only set the attribute, as the browser does.
const native = { show: HTMLDialogElement.prototype.showModal, close: HTMLDialogElement.prototype.close };
beforeAll(() => {
  HTMLDialogElement.prototype.showModal = function (this: HTMLDialogElement) {
    this.setAttribute("open", "");
  };
  HTMLDialogElement.prototype.close = function (this: HTMLDialogElement) {
    this.removeAttribute("open");
  };
});
afterAll(() => {
  HTMLDialogElement.prototype.showModal = native.show;
  HTMLDialogElement.prototype.close = native.close;
});

const row = (name: string) => document.querySelector<HTMLElement>(`[data-name="${name}"]`)?.closest("tr") as HTMLElement;
const where = (part: string) => document.querySelector<HTMLElement>(`[data-part="${part}"]`) as HTMLElement;

describe("DomainsView", () => {
  it("says where each part is reached from this name, and whether its own name gets its visitors", () => {
    render(DomainsView, { view: { kind: "shown", answer: listed } });
    expect(where("app").textContent).toContain("https://app.example.com/app");
    expect(where("app").textContent).toContain(t.where.proven);
    // Cloud Admin's own name failed its check: it is reached on the address, at /ops.
    expect(where("ops").textContent).toContain(`https://${IPV4}/ops`);
    expect(where("ops").textContent).toContain(t.where.own("ops.example.com"));
    expect(where("ops").textContent).toContain(t.where.waiting);
    for (const part of ["site", "app", "auth", "mcp", "api", "ops"]) {
      expect(where(part).textContent, part).toContain(t.parts[part]!.name);
    }
  });

  it("lists every name with what it opens, where its DNS points and its certificate, in plain words", () => {
    render(DomainsView, { view: { kind: "shown", answer: listed } });
    const ops = row("ops.example.com");
    expect(ops.textContent).toContain(t.parts.ops!.name);
    expect(ops.textContent).toContain(t.certificate.failed);
    expect(ops.textContent).toContain("no answer over HTTPS: the edge has no certificate for it yet");
    const address = row(IPV4);
    expect(address.textContent).toContain(t.list.address);
    expect(address.textContent).toContain(t.list.here);
    expect(address.textContent).toContain(t.list.everyPart);
    const sh = row("whatever-it-becomes.sh");
    expect(sh.textContent).toContain(t.source.admin);
    expect(sh.textContent).toContain(t.dns.unchecked);
    expect(sh.textContent).toContain(t.list.never);
    expect(screen.getByText(t.list.spaces(2))).toBeTruthy();
  });

  it("offers Remove only for a name added here that this page is not open on", () => {
    render(DomainsView, { view: { kind: "shown", answer: listed } });
    expect(within(row("whatever-it-becomes.sh")).getByRole("button", { name: t.list.remove })).toBeTruthy();
    expect(within(row("example.com")).queryByRole("button", { name: t.list.remove })).toBeNull();
    expect(within(row(IPV4)).queryByRole("button", { name: t.list.remove })).toBeNull();
    expect(listed.names.filter(removable).map((each) => each.name)).toEqual(["whatever-it-becomes.sh"]);
  });

  it("adds a name with any ending and the part it opens, from the page's main action", async () => {
    const onadd = vi.fn();
    render(DomainsView, { view: { kind: "shown", answer: listed }, onadd });
    const user = userEvent.setup();
    await user.click(screen.getByRole("button", { name: t.add.open }));
    const dialog = screen.getByRole("dialog", { name: t.add.title });
    await user.type(within(dialog).getByLabelText(t.add.name), "  Panel.Example.SH ");
    await user.selectOptions(within(dialog).getByLabelText(t.add.part), "ops");
    await user.click(within(dialog).getByRole("button", { name: t.add.submit }));
    expect(onadd).toHaveBeenCalledWith({ name: "Panel.Example.SH", part: "ops" });
    expect(addOf("example.sh", "")).toEqual({ name: "example.sh", part: null });
  });

  it("says in its status how many parts have a proven name of their own", () => {
    const { unmount } = render(DomainsView, { view: { kind: "shown", answer: listed } });
    expect(screen.getByText(t.status(provenParts(listed), 6))).toBeTruthy();
    expect(provenParts(listed)).toBe(5);
    unmount();
    render(DomainsView, { view: { kind: "shown", answer: addressOnly } });
    expect(screen.getByText(t.status(0, 6))).toBeTruthy();
  });

  it("checks a name now, and removes one only once confirmed", async () => {
    const oncheck = vi.fn();
    const onremove = vi.fn();
    render(DomainsView, { view: { kind: "shown", answer: listed }, oncheck, onremove });
    const user = userEvent.setup();
    await user.click(within(row("ops.example.com")).getByRole("button", { name: t.list.check }));
    expect(oncheck).toHaveBeenCalledWith("ops.example.com");
    await user.click(within(row("whatever-it-becomes.sh")).getByRole("button", { name: t.list.remove }));
    expect(onremove).not.toHaveBeenCalled();
    const dialog = screen.getByRole("dialog", { name: t.removeConfirm.title("whatever-it-becomes.sh") });
    expect(dialog.textContent).toContain(t.removeConfirm.title("whatever-it-becomes.sh"));
    await user.click(within(dialog).getByRole("button", { name: t.removeConfirm.confirm }));
    expect(onremove).toHaveBeenCalledWith("whatever-it-becomes.sh");
  });

  it("says what a change recorded, and a refusal in the hub's words", () => {
    const { unmount } = render(DomainsView, { view: { kind: "shown", answer: added.hosts, recorded: added.recorded } });
    expect(screen.getByRole("status").textContent).toContain(added.recorded);
    unmount();
    const error = new ApiError("name_from_install", "app.example.com comes from the install's config", "/cloud/settings/domains", 409);
    render(DomainsView, { view: { kind: "shown", answer: listed, error } });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(t.refusals.name_from_install!.title);
    expect(alert.textContent).toContain(error.message);
  });

  it("shows staff everything and lets them change nothing", () => {
    render(DomainsView, { view: { kind: "shown", answer: staffSees } });
    expect(screen.queryByRole("button", { name: t.list.check })).toBeNull();
    expect(screen.queryByRole("button", { name: t.add.open })).toBeNull();
    expect(row("ops.example.com")).toBeTruthy();
  });

  it("works on the address alone, before any name, and says its certificate is not trusted", () => {
    render(DomainsView, { view: { kind: "shown", answer: addressOnly } });
    expect(where("ops").textContent).toContain(`https://${IPV4}/ops`);
    expect(where("ops").textContent).toContain(t.where.none);
    expect(row(IPV4).textContent).toContain(t.certificate.untrusted);
  });

  it("offers the sign-in a refusal names", () => {
    const error = new ApiError("sign_in_required", "Sign in.", "/auth/login?return_to=%2Fcloud%2Fsettings%2Fdomains", 401);
    render(DomainsView, { view: { kind: "refused", error } });
    expect(screen.getByRole("alert").textContent).toContain(t.refusals.sign_in_required!.title);
    expect(screen.getByRole("link").getAttribute("href")).toBe(error.next);
  });

  it("has words for every refusal the Domains endpoints declare", () => {
    for (const code of [...hostsList.refusals, ...hostsAdd.refusals, ...hostsCheck.refusals, ...hostsRemove.refusals]) {
      expect(t.refusals[code], code).toBeTruthy();
    }
  });

  it("names no product in its words, so one build serves any brand", () => {
    expect(words.toLowerCase()).not.toContain("devagotchi");
  });
});
