import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { machinesAdd, machinesReadyGet } from "../../../../api/generated/machines.ts";
import AddMachineView from "./AddMachineView.svelte";
import { content } from "./content.ts";
import { added, knowledge, limit, nameTaken, notEnrolled, offline, online, revoked, signedOut, silent, withCode } from "./fixtures.ts";
import { pacing, slower } from "./pacing.ts";
import { meta } from "../meta.ts";

describe("AddMachineView", () => {
  it("asks which system and a name, and adds it", async () => {
    const onadd = vi.fn();
    render(AddMachineView, { view: { kind: "choose" }, onadd });
    const submit = screen.getByRole("button", { name: content.choose.submit }) as HTMLButtonElement;
    expect(submit.disabled).toBe(true);
    const systems = screen.getAllByRole("radio").map((radio) => radio.closest("label")?.textContent?.trim());
    expect(systems).toEqual([content.systems.linux, content.systems.windows, content.systems.macos]);
    await userEvent.click(screen.getByRole("radio", { name: content.systems.windows }));
    await userEvent.type(screen.getByRole("textbox", { name: content.choose.name }), " desk ");
    await userEvent.click(submit);
    expect(onadd).toHaveBeenCalledWith("desk", "windows");
  });

  it("says when the name will not do, and lets the person choose another", () => {
    render(AddMachineView, { view: { kind: "choose", error: nameTaken }, onrestart: () => {} });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(content.refusals.name_taken?.title);
    expect(within(alert).getByRole("button", { name: content.refusals.name_taken?.action })).toBeTruthy();
    expect(screen.getByRole("textbox", { name: content.choose.name })).toBeTruthy();
  });

  it("sends an account at its limit to the account page", async () => {
    const onnext = vi.fn();
    render(AddMachineView, { view: { kind: "choose", error: limit }, onnext });
    await userEvent.click(screen.getByRole("button", { name: content.refusals.machine_limit?.action }));
    expect(onnext).toHaveBeenCalledWith("/account");
  });

  it("shows the one line for the system chosen, to copy, and where to approve its code", () => {
    render(AddMachineView, { view: { kind: "waiting", system: "windows", added, ready: notEnrolled } });
    expect(screen.getByText(added.windows)).toBeTruthy();
    expect(screen.queryByText(added.linux)).toBeNull();
    expect(screen.getByRole("button", { name: content.run.copy })).toBeTruthy();
    expect(screen.getByText(content.code.body)).toBeTruthy();
    expect(screen.getByRole("link", { name: content.code.open }).getAttribute("href")).toBe(added.approve);
    const statuses = screen.getAllByRole("status").map((status) => status.textContent ?? "");
    expect(statuses.some((text) => text.includes(content.states.not_enrolled))).toBe(true);
  });

  it("gives macOS the line Linux has", () => {
    render(AddMachineView, { view: { kind: "waiting", system: "macos", added } });
    expect(screen.getByText(added.linux)).toBeTruthy();
    expect(screen.getByText(content.run.where.macos)).toBeTruthy();
  });

  it("says there is nothing to approve when the line carries its own code", () => {
    render(AddMachineView, { view: { kind: "waiting", system: "linux", added: withCode } });
    expect(screen.getByText(content.code.none)).toBeTruthy();
    expect(screen.queryByRole("link", { name: content.code.open })).toBeNull();
  });

  it("waits for it to come online once it joined, in the hub's words", () => {
    render(AddMachineView, { view: { kind: "waiting", system: "linux", added, ready: offline } });
    const status = screen.getAllByRole("status").find((each) => each.textContent?.includes(content.states.offline));
    expect(status?.textContent).toContain(offline.message);
    expect(screen.queryByRole("link", { name: content.code.open })).toBeNull();
  });

  it("says when its broker is silent, with what to do, and when the hub did not answer", () => {
    render(AddMachineView, { view: { kind: "waiting", system: "linux", added, ready: silent, unreachable: true } });
    expect(screen.getByText(content.states.link_up_broker_silent)).toBeTruthy();
    expect(document.body.textContent).toContain(silent.next);
    expect(screen.getByText(content.unreachable)).toBeTruthy();
  });

  it("says when it is online, and offers to add another", async () => {
    const onrestart = vi.fn();
    render(AddMachineView, { view: { kind: "online", system: "linux", added, ready: online }, onrestart });
    expect(screen.getByText(content.states.online)).toBeTruthy();
    expect(screen.getByText(content.online.body("desk"))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.online.next }));
    expect(onrestart).toHaveBeenCalledOnce();
  });

  it("says when its time ran out, and starts again", async () => {
    const onrestart = vi.fn();
    render(AddMachineView, { view: { kind: "timed_out", system: "linux", added, ready: notEnrolled }, onrestart });
    expect(screen.getByRole("alert").textContent).toContain(content.timedOut.title);
    await userEvent.click(screen.getByRole("button", { name: content.timedOut.retry }));
    expect(onrestart).toHaveBeenCalledOnce();
  });

  it("says when it was revoked", () => {
    render(AddMachineView, { view: { kind: "timed_out", system: "linux", added, ready: revoked } });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(content.states.revoked);
    expect(alert.textContent).toContain(revoked.next);
  });

  it("sends someone signed out to sign in", async () => {
    const onnext = vi.fn();
    render(AddMachineView, { view: { kind: "refused", error: signedOut }, onnext });
    await userEvent.click(screen.getByRole("button", { name: content.refusals.sign_in_required?.action }));
    expect(onnext).toHaveBeenCalledWith(signedOut.next);
  });

  it("asks less often each time, never faster than first nor slower than slowest", () => {
    let wait: number = pacing.firstMs;
    const waits = [wait];
    for (let i = 0; i < 10; i += 1) waits.push((wait = slower(wait)));
    expect(waits[1]).toBeGreaterThan(pacing.firstMs);
    expect(Math.max(...waits)).toBe(pacing.slowestMs);
    expect(waits.every((each, i) => i === 0 || each >= (waits[i - 1] as number))).toBe(true);
  });

  it("has words for every refusal the two endpoints declare", () => {
    for (const code of [...machinesAdd.refusals, ...machinesReadyGet.refusals]) {
      expect(content.refusals[code], code).toBeTruthy();
    }
  });

  it("is a tab of its domain's navigation", () => {
    expect(meta.tabs.add.label).toBeTruthy();
  });
  it("explains its words and why one line is enough, from the hub's knowledge", async () => {
    render(AddMachineView, { view: { kind: "choose" }, knowledge });
    const broker = screen.getByRole("button", { name: "Broker" });
    const tip = document.getElementById(broker.getAttribute("aria-describedby") ?? "");
    expect(tip?.textContent).toBe(knowledge.term("machines.broker.term")?.text);
    const why = knowledge.drop(content.knowledge.why);
    await userEvent.click(screen.getByRole("button", { name: why?.title }));
    expect(screen.getByRole("dialog", { name: why?.title }).textContent).toContain(why?.text);
  });

  it("offers a sourced fact while it waits", () => {
    render(AddMachineView, { view: { kind: "waiting", system: "linux", added, ready: notEnrolled }, knowledge });
    const facts = knowledge.facts(...content.knowledge.factDomains);
    expect(facts.length).toBeGreaterThan(0);
    expect(screen.getByRole("heading", { name: content.knowledge.factsHeading })).toBeTruthy();
    expect(screen.getByRole("link", { name: content.knowledge.source }).getAttribute("href")).toMatch(/^https:\/\//);
  });

  it("works the same with no knowledge: no words, no explainer, no facts", () => {
    render(AddMachineView, { view: { kind: "waiting", system: "linux", added, ready: notEnrolled } });
    expect(screen.queryByRole("heading", { name: content.knowledge.factsHeading })).toBeNull();
    expect(screen.queryByText(content.knowledge.words)).toBeNull();
  });
});
