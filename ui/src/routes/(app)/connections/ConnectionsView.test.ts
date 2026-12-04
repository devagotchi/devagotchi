import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { connectionsAdd, connectionsList, connectionsRemove } from "../../../api/generated/connections.ts";
import ConnectionsView from "./ConnectionsView.svelte";
import { content } from "./content.ts";
import { added, github, keyRefused, list, none, resend, signedOut, unavailable } from "./fixtures.ts";
import { meta } from "./meta.ts";

describe("ConnectionsView", () => {
  it("says it is reading the connections", () => {
    render(ConnectionsView, { view: { kind: "loading" } });
    expect(screen.getByRole("status").textContent).toBe(content.loading);
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(content.title);
  });

  it("shows each connection by its key's last four, when it was added and last called", () => {
    render(ConnectionsView, { view: { kind: "shown", list } });
    const connected = screen.getByRole("list", { name: content.connected.label });
    const [first, second] = within(connected).getAllByRole("listitem").map((row) => row.textContent ?? "");
    expect(within(connected).getAllByRole("listitem")).toHaveLength(2);
    expect(first).toContain(resend.name);
    expect(first).toContain(resend.title);
    expect(first).toContain(content.connected.key(resend.hint));
    expect(first).toContain(content.connected.used(content.time(resend.last_used_at as string)));
    expect(second).toContain(content.connected.never);
    expect(second).toContain(content.connected.added(content.time(github.created_at)));
  });

  it("says nothing is connected yet and still offers every service", () => {
    render(ConnectionsView, { view: { kind: "shown", list: none } });
    expect(screen.getByText(content.connected.empty.title)).toBeTruthy();
    const select = screen.getByRole("combobox", { name: content.add.service }) as HTMLSelectElement;
    expect([...select.options].map((option) => option.value)).toEqual(none.services.map((service) => service.id));
  });

  it("links to where the chosen service's key is made and says what it looks like", async () => {
    render(ConnectionsView, { view: { kind: "shown", list: none } });
    const [first] = none.services;
    expect(screen.getByRole("link", { name: content.add.keysAt(first?.title ?? "") }).getAttribute("href")).toBe(first?.keys_at);
    await userEvent.selectOptions(screen.getByRole("combobox", { name: content.add.service }), "github");
    const github = none.services.find((service) => service.id === "github");
    expect(screen.getByRole("link", { name: content.add.keysAt(github?.title ?? "") }).getAttribute("href")).toBe(github?.keys_at);
    expect(screen.getByText(content.add.keyHint(github?.key_hint ?? ""))).toBeTruthy();
  });

  it("connects the chosen service with its name and key, trimmed", async () => {
    const onadd = vi.fn();
    render(ConnectionsView, { view: { kind: "shown", list: none }, onadd });
    await userEvent.selectOptions(screen.getByRole("combobox", { name: content.add.service }), "stripe");
    await userEvent.type(screen.getByLabelText(content.add.name), "stripe-test");
    await userEvent.type(screen.getByLabelText(content.add.key), "  rk_test_0000  ");
    await userEvent.click(screen.getByRole("button", { name: content.add.submit }));
    expect(onadd).toHaveBeenCalledWith({ service: "stripe", name: "stripe-test", key: "rk_test_0000" });
  });

  it("asks for a key before it connects anything", () => {
    render(ConnectionsView, { view: { kind: "shown", list: none } });
    expect((screen.getByRole("button", { name: content.add.submit }) as HTMLButtonElement).disabled).toBe(true);
    expect(screen.getByLabelText(content.add.key).getAttribute("type")).toBe("password");
  });

  it("holds the form while the service checks the key", () => {
    render(ConnectionsView, { view: { kind: "shown", list, adding: true } });
    const busy = screen.getByRole("button", { name: content.add.adding });
    expect(busy.getAttribute("aria-busy")).toBe("true");
  });

  it("removes a connection by its name", async () => {
    const onremove = vi.fn();
    render(ConnectionsView, { view: { kind: "shown", list }, onremove });
    await userEvent.click(screen.getByRole("button", { name: content.connected.removeLabel(github.name) }));
    expect(onremove).toHaveBeenCalledWith(github.name);
  });

  it("says a connection is being removed", () => {
    render(ConnectionsView, { view: { kind: "shown", list, removing: resend.name } });
    const button = screen.getByRole("button", { name: content.connected.removeLabel(resend.name) });
    expect(button.textContent?.trim()).toBe(content.connected.removing);
  });

  it("shows what a change recorded", () => {
    render(ConnectionsView, { view: { kind: "shown", list: added.list, recorded: added.recorded } });
    const said = screen.getAllByRole("status").map((status) => status.textContent ?? "");
    expect(said.some((text) => text.includes(content.recorded) && text.includes(added.recorded))).toBe(true);
    expect(within(screen.getByRole("list", { name: content.connected.label })).getAllByRole("listitem")).toHaveLength(3);
  });

  it("says why a key was refused, and lets the person try again", async () => {
    const onretry = vi.fn();
    render(ConnectionsView, { view: { kind: "shown", list, error: keyRefused }, onretry });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(content.refusals.key_refused?.title);
    expect(alert.textContent).toContain(keyRefused.message);
    await userEvent.click(within(alert).getByRole("button", { name: content.refusals.key_refused?.action }));
    expect(onretry).toHaveBeenCalledOnce();
  });

  it("sends someone signed out to sign in", async () => {
    const onnext = vi.fn();
    render(ConnectionsView, { view: { kind: "refused", error: signedOut }, onnext });
    await userEvent.click(screen.getByRole("button", { name: content.refusals.sign_in_required?.action }));
    expect(onnext).toHaveBeenCalledWith(signedOut.next);
  });

  it("reads out a next that is words, and offers to try again", async () => {
    const onretry = vi.fn();
    render(ConnectionsView, { view: { kind: "refused", error: unavailable }, onretry });
    expect(screen.getByRole("alert").textContent).toContain(unavailable.next);
    await userEvent.click(screen.getByRole("button", { name: content.refusals.issuer_unavailable?.action }));
    expect(onretry).toHaveBeenCalledOnce();
  });

  it("shows the guide for an app with this hub's own addresses", () => {
    render(ConnectionsView, { view: { kind: "shown", list } });
    expect(screen.getByRole("heading", { name: content.guide.title })).toBeTruthy();
    expect(screen.getByRole("link", { name: content.guide.keys }).getAttribute("href")).toBe(list.keys_url);
  });

  it("has words for every refusal the three endpoints declare", () => {
    for (const code of [...connectionsList.refusals, ...connectionsAdd.refusals, ...connectionsRemove.refusals]) {
      expect(content.refusals[code], code).toBeTruthy();
    }
  });

  it("is a domain of the navigation", () => {
    expect(meta.label).toBeTruthy();
  });
});
