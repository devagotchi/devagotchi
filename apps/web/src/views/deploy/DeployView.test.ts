import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import DeployView from "./DeployView.svelte";
import { content } from "./content.ts";
import { fixtures } from "./fixtures.ts";
import { heard, stepTone, tail } from "./state.ts";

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

const ready = (run: (typeof fixtures)["asking"]) => ({ kind: "ready" as const, run, live: true });

describe("DeployView", () => {
  it("names the AI driving the run, its model as it says, and when it last acted", () => {
    render(DeployView, { view: ready(fixtures.running), now: fixtures.at });
    expect(screen.getByText("Codex")).toBeTruthy();
    expect(screen.getByText(content.driver.seen(content.ago(2)))).toBeTruthy();
    expect(screen.getByText(/did not say its model/)).toBeTruthy();
  });

  it("shows what a running step runs and the end of what it printed", () => {
    render(DeployView, { view: ready(fixtures.running), now: fixtures.at });
    const install = document.querySelector('[data-step="install"]') as HTMLElement;
    expect(within(install).getByText(content.step.running)).toBeTruthy();
    expect(install.textContent).toContain("bash install.sh --domain example.com");
    expect(install.textContent).toContain("waiting for the hub to answer");
  });

  it("asks the operator's yes for the answers, and sends it", async () => {
    const onact = vi.fn();
    render(DeployView, { view: ready(fixtures.confirming), now: fixtures.at, onact });
    expect(screen.getByText("example.com")).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.answers.confirm }));
    expect(onact).toHaveBeenCalledWith("confirm", "ask");
    await userEvent.click(screen.getByRole("button", { name: content.answers.change }));
    expect(onact).toHaveBeenCalledWith("change", "ask");
  });

  it("runs a step shown first only on the operator's press", async () => {
    const onact = vi.fn();
    render(DeployView, { view: ready(fixtures.approving), now: fixtures.at, onact });
    expect(screen.getByText(content.approve.title)).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.run.shown }));
    expect(onact).toHaveBeenCalledWith("run", "install");
  });

  it("asks for the whole plan's approval first, each step's commands filled in and its files' hashes shown", async () => {
    const onact = vi.fn();
    render(DeployView, { view: ready(fixtures.planning), now: fixtures.at, onact });
    expect(screen.getByText(content.plan.title)).toBeTruthy();
    expect(document.body.textContent).toContain("bash preflight.sh --edition self-hosted");
    expect(document.body.textContent).toContain(content.upload.count(3));
    await userEvent.click(screen.getByRole("button", { name: content.plan.button }));
    expect(onact).toHaveBeenCalledWith("approve_plan", undefined);
  });

  it("says why a step failed and what to do, with Try again", async () => {
    const onact = vi.fn();
    render(DeployView, { view: ready(fixtures.failed), now: fixtures.at, onact });
    const [alert] = screen.getAllByRole("alert");
    if (!alert) throw new Error("no alert");
    expect(alert.textContent).toContain("could not be reached over SSH");
    expect(alert.textContent).toContain("ssh-add -l");
    await userEvent.click(within(alert).getByRole("button", { name: content.failed.retry }));
    expect(onact).toHaveBeenCalledWith("retry", "preflight");
  });

  it("gives the operator's links and opens them through the chat when it is in one", async () => {
    const onopen = vi.fn();
    render(DeployView, { view: ready(fixtures.operator), now: fixtures.at, onopen, place: "chat" });
    const make = screen.getByRole("link", { name: /Make the token, limited to this domain/ });
    expect(make.getAttribute("href")).toContain("dash.cloudflare.com");
    await userEvent.click(make);
    expect(onopen).toHaveBeenCalledWith("https://dash.cloudflare.com/profile/api-tokens");
  });

  it("makes the claim link the big button once the install printed it", () => {
    render(DeployView, { view: ready(fixtures.claimable), now: fixtures.at });
    const open = screen.getByRole("link", { name: content.claim.open });
    expect(open.getAttribute("href")).toBe(fixtures.claimable.claim_url);
  });

  it("shows only the acts the engine lists: resume on a paused run, nothing on a finished one", () => {
    const { unmount } = render(DeployView, { view: ready(fixtures.paused), now: fixtures.at });
    expect(screen.getByRole("button", { name: content.controls.resume })).toBeTruthy();
    expect(screen.queryByRole("button", { name: content.controls.pause })).toBeNull();
    unmount();
    render(DeployView, { view: ready(fixtures.finished), now: fixtures.at });
    expect(screen.queryByRole("button", { name: content.controls.stop })).toBeNull();
    expect(screen.queryByRole("button", { name: content.controls.resume })).toBeNull();
  });

  it("asks before it stops the run", async () => {
    const onact = vi.fn();
    render(DeployView, { view: ready(fixtures.running), now: fixtures.at, onact });
    await userEvent.click(screen.getByRole("button", { name: content.controls.stop }));
    expect(onact).not.toHaveBeenCalled();
    await userEvent.click(screen.getByRole("button", { name: content.stop.yes }));
    expect(onact).toHaveBeenCalledWith("stop");
  });
});

describe("a secret the run asks for", () => {
  it("takes the server's password in a field on this computer's page, by its name in the vault, and lets it go at once", async () => {
    const onsave = vi.fn();
    render(DeployView, { view: ready(fixtures.password), now: fixtures.at, onsave });
    const step = document.querySelector('[data-step="ssh_password"]') as HTMLElement;
    expect(step.textContent).toContain(content.secret.kept("vaultix://local/setup/servers/vm140#VM140_SSH_PASSWORD"));
    const field = within(step).getByLabelText(content.secret.label) as HTMLInputElement;
    expect(field.type).toBe("password");
    await userEvent.type(field, "typed here only");
    await userEvent.click(within(step).getByRole("button", { name: content.secret.save }));
    expect(onsave).toHaveBeenCalledWith("vaultix://local/setup/servers/vm140#VM140_SSH_PASSWORD", "typed here only");
    expect(field.value, "the value is not kept in the page").toBe("");
  });

  it("never takes one in a chat's frame: it sends the person to this computer's page", () => {
    render(DeployView, { view: ready(fixtures.password), now: fixtures.at, place: "chat" });
    const step = document.querySelector('[data-step="ssh_password"]') as HTMLElement;
    expect(step.querySelector("input")).toBeNull();
    expect(step.textContent).toContain(content.secret.onThePage);
  });

  it("says where a saved one is kept, with no field", () => {
    render(DeployView, { view: ready(fixtures.passwordSaved), now: fixtures.at });
    const step = document.querySelector('[data-step="ssh_password"]') as HTMLElement;
    expect(step.textContent).toContain(content.secret.kept("vaultix://local/setup/servers/vm140#VM140_SSH_PASSWORD"));
    expect(step.querySelector("input")).toBeNull();
  });

  it("shows a field for each secret the AI asked for by name", async () => {
    const onsave = vi.fn();
    render(DeployView, { view: ready(fixtures.asked), now: fixtures.at, onsave });
    const asked = document.querySelector('[data-secret="CLOUDFLARE_DNS_TOKEN"]') as HTMLElement;
    expect(screen.getByText(content.secret.asked)).toBeTruthy();
    expect(asked.textContent).toContain("vaultix://local/setup/providers/cloudflare#CLOUDFLARE_DNS_TOKEN");
    await userEvent.type(within(asked).getByLabelText(content.secret.label), "dns-token-value");
    await userEvent.click(within(asked).getByRole("button", { name: content.secret.save }));
    expect(onsave).toHaveBeenCalledWith("vaultix://local/setup/providers/cloudflare#CLOUDFLARE_DNS_TOKEN", "dns-token-value");
  });
});

describe("the deploy view's states", () => {
  it("tones a step by its state, and keeps the last lines of output", () => {
    expect(stepTone("done")).toBe("success");
    expect(stepTone("failed")).toBe("danger");
    expect(stepTone("awaiting_operator")).toBe("pending");
    expect(tail("a\nb\nc\nd\n", 2)).toBe("c\nd");
  });

  it("hears the AI as live, quiet, then gone", () => {
    const run = fixtures.running;
    expect(heard(run, run.driver.seen_at + 10_000)).toBe("live");
    expect(heard(run, run.driver.seen_at + 5 * 60_000)).toBe("silent");
    expect(heard(run, run.driver.seen_at + 60 * 60_000)).toBe("lapsed");
  });
});
