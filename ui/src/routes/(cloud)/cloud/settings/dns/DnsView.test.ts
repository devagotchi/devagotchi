import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { ApiError } from "../../../../../api/call.ts";
import { dnsFix, dnsGet, type DnsAnswer } from "../../../../../api/generated/dns.ts";
import { content } from "../../content.ts";
import { dns as t } from "./content.ts";
import words from "./content.ts?raw";
import DnsView from "./DnsView.svelte";
import {
  HOSTS,
  IPV4,
  NOW,
  allRight,
  appElsewhere,
  byHand,
  byHandOnly,
  fixedAll,
  fixedLeft,
  fixingSoFar,
  freshZone,
  hostedSpaces,
  noAddress,
  noNames,
  noProvider,
  noZone,
  pending,
  refusedSteps,
  staffSees,
  tokenRefused,
  unreachable,
} from "./fixtures.ts";
import { changesMade, fixOf, needingFix, statusOf, whenSeenAgain, type DnsScreenState } from "./state.ts";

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

type Shown = Extract<DnsScreenState, { kind: "shown" }>;
const shown = (answer: DnsAnswer, more: Partial<Shown> = {}): { view: DnsScreenState } => ({ view: { kind: "shown", answer, at: NOW, ...more } });
const statusLine = () => document.querySelector<HTMLElement>("[data-status]")!;
const row = (host: string) => document.querySelector<HTMLElement>(`.host[data-host='${host}']`)!;
const button = (name: string) => screen.getByRole("button", { name });
const fixButtons = () => screen.queryAllByRole("button", { name: /^Fix/ });

describe("DnsView", () => {
  it("says every address points at this server, and offers no fix", () => {
    render(DnsView, shown(allRight));
    expect(statusLine().dataset.status).toBe("right");
    expect(statusLine().textContent).toContain(t.status.right(7));
    expect(statusLine().textContent).toContain(t.read.right);
    const list = screen.getByRole("list", { name: t.hosts.label });
    expect(within(list).getAllByText(t.states.right)).toHaveLength(7);
    expect(fixButtons()).toHaveLength(0);
  });

  it("lists each of the service's addresses in the hub's order, with what it is for in plain words", () => {
    render(DnsView, shown(byHand));
    const rows = [...document.querySelectorAll<HTMLElement>(".host")];
    expect(rows.map((each) => each.dataset.host)).toEqual(HOSTS.map(([, host]) => host));
    for (const [role, host] of HOSTS) {
      expect(row(host).textContent, host).toContain(t.roles[role]!.name);
    }
    expect(row("mcp.example.com").textContent).toContain("The AI address");
    expect(row("ops.example.com").textContent).toContain("The operations panel");
  });

  it("on a hosted service, lists the one wildcard every customer's address needs, which a fix sets", () => {
    render(DnsView, shown(hostedSpaces));
    expect(statusLine().textContent).toContain(t.status.change(1, 8));
    const wildcard = row("*.hub.example.com");
    expect(wildcard.textContent).toContain(t.roles.spaces!.name);
    expect(wildcard.textContent).toContain(t.states.missing);
    expect(fixButtons().length).toBeGreaterThan(0);
  });

  it("says how many addresses need a change, each one's state, what it points at now and what it should", () => {
    render(DnsView, shown(byHand));
    expect(statusLine().textContent).toContain(t.status.change(5, 7));
    expect(statusLine().textContent).toContain(t.read.change("Cloudflare"));
    expect(statusLine().textContent).not.toContain(byHand.message);
    expect(Object.fromEntries([...document.querySelectorAll<HTMLElement>(".host")].map((each) => [each.dataset.host, each.dataset.state]))).toEqual({
      "example.com": "right",
      "www.example.com": "missing",
      "app.example.com": "elsewhere",
      "auth.example.com": "elsewhere",
      "mcp.example.com": "elsewhere",
      "api.example.com": "right",
      "ops.example.com": "missing",
    });
    const auth = row("auth.example.com");
    expect(auth.textContent).toContain(t.states.elsewhere);
    const [now, want] = [...auth.querySelectorAll("dd")];
    expect(now?.textContent).toContain("198.51.100.4");
    expect(want?.textContent).toContain(IPV4);
    expect(auth.textContent).toContain("Its A record points at 198.51.100.4.");
    expect(auth.textContent).not.toContain(t.hosts.replaces("auth.example.com"));
    expect(row("www.example.com").querySelector("dd")?.textContent).toContain(t.hosts.nothing);
  });

  it("makes an address another server answers obvious, and says fixing it moves it to this server", () => {
    render(DnsView, shown(appElsewhere));
    expect(statusLine().textContent).toContain(t.status.change(1, 7));
    const app = row("app.example.com");
    expect(app.textContent).toContain(t.states.elsewhere);
    expect(within(app).getByText(t.hosts.proxied)).toBeTruthy();
    expect(app.textContent).toContain("198.51.100.20");
    expect(app.textContent).toContain("Its A record 198.51.100.20 is proxied, so the provider's edge answers in place of this server.");
    expect(app.textContent).toContain(t.hosts.replaces("app.example.com"));
    expect(t.hosts.replaces("app.example.com")).toContain("app.example.com moves to this server");
    expect(within(app).getByRole("button", { name: t.hosts.fixLabel("app.example.com") })).toBeTruthy();
  });

  it("confirms a fix of every address, listing each change exactly, a replacement only once ticked", async () => {
    const onfix = vi.fn();
    render(DnsView, { ...shown(byHand), onfix });
    const user = userEvent.setup();
    await user.click(button(t.fixAll(5)));
    const dialog = screen.getByRole("dialog", { name: t.confirm.title(5) });
    expect(dialog.textContent).toContain(t.confirm.description("Cloudflare", "example.com"));
    const changes = [...dialog.querySelectorAll<HTMLElement>(".changes li")].map((each) => each.textContent?.trim());
    expect(changes).toEqual([
      `Add A ${IPV4} (DNS only)`,
      "Remove CNAME preview.example.net (proxied)",
      `Add A ${IPV4} (DNS only)`,
      `Change A 198.51.100.4 (DNS only) to A ${IPV4} (DNS only)`,
      `Change A ${IPV4} (proxied) to A ${IPV4} (DNS only)`,
      `Add A ${IPV4} (DNS only)`,
    ]);
    const app = within(dialog).getByRole("checkbox", { name: t.confirm.replace("app.example.com") }) as HTMLInputElement;
    const mcp = within(dialog).getByRole("checkbox", { name: t.confirm.replace("mcp.example.com") }) as HTMLInputElement;
    expect(within(dialog).getAllByRole("checkbox")).toHaveLength(2);
    expect([app.checked, mcp.checked]).toEqual([false, false]);
    expect(within(dialog).getAllByText(t.confirm.leftUnless)).toHaveLength(2);
    expect(within(dialog).getByRole("button", { name: t.confirm.go(3) })).toBeTruthy();

    await user.click(app);
    expect(within(dialog).getByRole("button", { name: t.confirm.go(5) })).toBeTruthy();
    await user.click(mcp);
    await user.click(within(dialog).getByRole("button", { name: t.confirm.go(6) }));
    expect(onfix).toHaveBeenCalledWith({
      hosts: ["www.example.com", "app.example.com", "auth.example.com", "mcp.example.com", "ops.example.com"],
      replace: ["app.example.com", "mcp.example.com"],
    });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("sends the replacements left unticked as hosts to leave, so the hub says why it left them", async () => {
    const onfix = vi.fn();
    render(DnsView, { ...shown(byHand), onfix });
    const user = userEvent.setup();
    await user.click(button(t.fixAll(5)));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: t.confirm.go(3) }));
    expect(onfix).toHaveBeenCalledWith({
      hosts: ["www.example.com", "app.example.com", "auth.example.com", "mcp.example.com", "ops.example.com"],
      replace: [],
    });
  });

  it("fixes one address from its row: a replacement waits until it is chosen", async () => {
    const onfix = vi.fn();
    render(DnsView, { ...shown(appElsewhere), onfix });
    const user = userEvent.setup();
    await user.click(button(t.hosts.fixLabel("app.example.com")));
    const dialog = screen.getByRole("dialog", { name: t.confirm.title(1) });
    expect(dialog.textContent).toContain(`Change A 198.51.100.20 (proxied) to A ${IPV4} (DNS only)`);
    const go = within(dialog).getByRole("button", { name: t.confirm.go(0) }) as HTMLButtonElement;
    expect(go.disabled).toBe(true);
    expect(within(dialog).getByText(t.confirm.nothing)).toBeTruthy();
    const replace = within(dialog).getByRole("checkbox", { name: t.confirm.replace("app.example.com") });
    const hint = document.getElementById(replace.getAttribute("aria-describedby") ?? "");
    expect(hint?.textContent).toContain("moves app.example.com to this server");
    await user.click(replace);
    await user.click(within(dialog).getByRole("button", { name: t.confirm.go(1) }));
    expect(onfix).toHaveBeenCalledWith({ hosts: ["app.example.com"], replace: ["app.example.com"] });
  });

  it("fixes an address that needs no replacement at once from its confirmation, and Cancel sends nothing", async () => {
    const onfix = vi.fn();
    render(DnsView, { ...shown(byHand), onfix });
    const user = userEvent.setup();
    await user.click(button(t.hosts.fixLabel("auth.example.com")));
    let dialog = screen.getByRole("dialog");
    expect(within(dialog).queryByRole("checkbox")).toBeNull();
    await user.click(within(dialog).getByRole("button", { name: t.confirm.cancel }));
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(onfix).not.toHaveBeenCalled();

    await user.click(button(t.hosts.fixLabel("auth.example.com")));
    dialog = screen.getByRole("dialog");
    await user.click(within(dialog).getByRole("button", { name: t.confirm.go(1) }));
    expect(onfix).toHaveBeenCalledWith({ hosts: ["auth.example.com"], replace: [] });
  });

  it("opens a fresh confirmation each time, with no replacement ticked from the last", async () => {
    render(DnsView, shown(byHand));
    const user = userEvent.setup();
    await user.click(button(t.fixAll(5)));
    await user.click(screen.getByRole("checkbox", { name: t.confirm.replace("app.example.com") }));
    await user.click(button(t.confirm.cancel));
    await user.click(button(t.fixAll(5)));
    expect((screen.getByRole("checkbox", { name: t.confirm.replace("app.example.com") }) as HTMLInputElement).checked).toBe(false);
  });

  it("creates both an address and its IPv6 address in a new zone", async () => {
    render(DnsView, shown(freshZone));
    expect(row("app.example.com").textContent).toContain("2001:db8::7");
    await userEvent.setup().click(button(t.fixAll(7)));
    const dialog = screen.getByRole("dialog");
    expect(within(dialog).queryAllByRole("checkbox")).toHaveLength(0);
    expect(within(dialog).getByRole("button", { name: t.confirm.go(14) })).toBeTruthy();
    expect(dialog.textContent).toContain("Add AAAA 2001:db8::7 (DNS only)");
  });

  it("shows what a fix changed, over the answer it came with", () => {
    render(DnsView, shown(fixedAll.answer, { fixed: fixedAll }));
    const made = screen.getByRole("list", { name: t.fixed.changedLabel });
    expect(within(made).getAllByRole("listitem")).toHaveLength(6);
    const lines = within(made)
      .getAllByRole("listitem")
      .map((each) => [each.dataset.host, each.querySelector("span:last-child")?.textContent]);
    expect(lines).toEqual(fixedAll.changed.map((done) => [done.host, t.change(done.change)]));
    expect(lines[1]).toEqual(["app.example.com", "Remove CNAME preview.example.net (proxied)"]);
    expect(screen.getByText(t.fixed.changed(6))).toBeTruthy();
    expect(screen.getByText(t.fixed.recorded)).toBeTruthy();
    expect(statusLine().dataset.status).toBe("right");
    expect(screen.queryByRole("list", { name: t.fixed.leftLabel })).toBeNull();
  });

  it("says which addresses a fix left as they were, and why, in the hub's words", () => {
    render(DnsView, shown(fixedLeft.answer, { fixed: fixedLeft }));
    expect(screen.getByText(t.fixed.changed(3))).toBeTruthy();
    const left = screen.getByRole("list", { name: t.fixed.leftLabel });
    expect(within(left).getAllByRole("listitem")).toHaveLength(2);
    expect(within(left).getAllByRole("listitem").map((each) => each.dataset.host)).toEqual(["app.example.com", "mcp.example.com"]);
    expect(left.textContent).toContain(fixedLeft.left[0]!.why);
    expect(screen.getByText(t.fixed.left(2))).toBeTruthy();
    expect(statusLine().textContent).toContain(t.status.change(2, 7));
  });

  it("waits while a fix is sent: its button says so, and every other control waits", () => {
    render(DnsView, shown(byHand, { busy: "fix" }));
    expect(button(t.fixing).getAttribute("aria-busy")).toBe("true");
    expect((button(t.hosts.fixLabel("app.example.com")) as HTMLButtonElement).disabled).toBe(true);
    expect((button(t.check) as HTMLButtonElement).disabled).toBe(true);
  });

  it("fills in the fix's steps while it runs, in the hub's words, with the next one being worked on", () => {
    render(DnsView, shown(byHand, { busy: "fix", steps: fixingSoFar }));
    expect(screen.getByRole("log").getAttribute("aria-busy")).toBe("true");
    expect(screen.getByText(t.steps.running)).toBeTruthy();
    const items = within(screen.getByRole("list", { name: t.steps.label })).getAllByRole("listitem");
    expect(items).toHaveLength(fixingSoFar.length + 1);
    expect(items[0]!.textContent).toContain("Found the zone example.com at Cloudflare");
    expect(items[2]!.textContent).toContain("Read www.example.com: no address records; it needs a change.");
    expect(items.at(-2)!.textContent).toContain("Recorded in the audit log as dns.create.");
    expect(items.at(-1)!.textContent).toContain(t.steps.working);
  });

  it("keeps every step of a finished fix, each host left marked, and a refused step marked failed", () => {
    const { unmount } = render(DnsView, shown(fixedLeft.answer, { fixed: fixedLeft, steps: fixedLeft.steps }));
    expect(screen.getByText(t.steps.done)).toBeTruthy();
    const list = screen.getByRole("list", { name: t.steps.label });
    expect(within(list).getAllByRole("listitem")).toHaveLength(fixedLeft.steps.length);
    expect(list.textContent).not.toContain(t.steps.working);
    expect(list.querySelectorAll(".step[data-tone='warning']")).toHaveLength(2);
    expect(list.textContent).toContain("Changed A 198.51.100.4 to A 203.0.113.7 at auth.example.com, at Cloudflare.");
    unmount();

    render(DnsView, shown(byHand, { steps: refusedSteps }));
    const failed = screen.getByRole("list", { name: t.steps.label }).querySelectorAll(".step[data-tone='danger']");
    expect(failed).toHaveLength(1);
    expect(failed[0]!.textContent).toContain("1004 DNS Validation Error");
  });

  it("shows a refused fix in the hub's words, and offers its next page unless it is this one", () => {
    const failed = new ApiError("dns_failed", "Made 1 change (www.example.com: create A 203.0.113.7). At app.example.com, delete CNAME preview.example.net (proxied) was not done.", t.paths.here, 502);
    const { unmount } = render(DnsView, shown(byHand, { error: failed }));
    let alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(t.refusals.dns_failed!.title);
    expect(alert.textContent).toContain(failed.message);
    expect(within(alert).queryByRole("link")).toBeNull();
    unmount();

    const noProviderNow = new ApiError("dns_no_provider", "No DNS provider is in use.", t.paths.providers, 409);
    render(DnsView, shown(byHand, { error: noProviderNow }));
    alert = screen.getByRole("alert");
    expect(within(alert).getByRole("link", { name: content.goNext }).getAttribute("href")).toBe(t.paths.providers);
  });

  it("lets staff see everything and change nothing, naming the permission it needs", () => {
    render(DnsView, shown(staffSees));
    expect(screen.getByText(content.staffOnly.needs("service:manage"))).toBeTruthy();
    expect(fixButtons()).toHaveLength(0);
    expect(document.querySelectorAll(".host")).toHaveLength(7);
    expect(row("app.example.com").textContent).toContain(t.hosts.replaces("app.example.com"));
    expect(screen.getAllByRole("button").map((each) => each.textContent?.trim())).toEqual([t.check]);
  });

  it("says no DNS provider is connected, leads to Providers, and lists what each address should have", () => {
    render(DnsView, shown(noProvider));
    expect(statusLine().textContent).toContain(t.status.no_provider);
    expect(statusLine().textContent).toContain(noProvider.message);
    const link = within(statusLine()).getByRole("link", { name: t.next.no_provider });
    expect(link.getAttribute("href")).toBe(t.paths.providers);
    expect(row("app.example.com").textContent).toContain(t.unread);
    expect(row("app.example.com").textContent).toContain(IPV4);
    expect(row("app.example.com").textContent).not.toContain(t.hosts.now);
    expect(screen.getByText(t.provider.none)).toBeTruthy();
    expect(fixButtons()).toHaveLength(0);
  });

  it("leads a missing zone and a refused token to Providers, and a provider that did not answer to reading again", async () => {
    const { unmount } = render(DnsView, shown(noZone));
    expect(within(statusLine()).getByRole("link", { name: t.next.no_zone }).getAttribute("href")).toBe(t.paths.providers);
    unmount();
    const again = render(DnsView, shown(tokenRefused));
    expect(statusLine().textContent).toContain(t.status.refused);
    expect(statusLine().textContent).toContain("Edit zone DNS");
    expect(within(statusLine()).getByRole("link", { name: t.next.refused })).toBeTruthy();
    again.unmount();
    const oncheck = vi.fn();
    render(DnsView, { ...shown(unreachable), oncheck });
    expect(within(statusLine()).queryByRole("link")).toBeNull();
    await userEvent.setup().click(within(statusLine()).getByRole("button", { name: t.check }));
    expect(oncheck).toHaveBeenCalled();
  });

  it("lists the records to set by hand at a provider the hub cannot set, and offers no fix", () => {
    render(DnsView, shown(byHandOnly));
    expect(statusLine().textContent).toContain(t.status.not_supported);
    expect(statusLine().textContent).toContain("Porkbun");
    expect(screen.getByText("Porkbun")).toBeTruthy();
    expect(row("www.example.com").textContent).toContain(IPV4);
    expect(fixButtons()).toHaveLength(0);
  });

  it("says the server's address is not set, with nothing to point at", () => {
    render(DnsView, shown(noAddress));
    expect(statusLine().textContent).toContain(t.status.no_address);
    expect(statusLine().textContent).toContain("DEVAGOTCHI_HUB_PUBLIC_IPV4");
    expect(within(statusLine()).queryByRole("link")).toBeNull();
    expect(row("app.example.com").textContent).toContain(t.provider.unknown);
  });

  it("says when the service has no domain, with no addresses to keep", () => {
    render(DnsView, shown(noNames));
    expect(statusLine().textContent).toContain(t.status.no_names);
    expect(screen.getByText(t.hosts.empty)).toBeTruthy();
    expect(screen.queryByRole("list", { name: t.hosts.label })).toBeNull();
  });

  it("shows the provider and the domain, and explains a domain whose nameservers do not point there yet", () => {
    const { unmount } = render(DnsView, shown(allRight));
    expect(document.querySelector("[data-provider='cloudflare']")?.textContent).toContain("Cloudflare");
    expect(document.querySelector("[data-zone='active']")?.textContent).toContain(t.provider.zoneStates.active);
    expect(screen.queryByText(t.provider.pending("Cloudflare"))).toBeNull();
    expect(screen.getByText(content.time(NOW))).toBeTruthy();
    unmount();
    render(DnsView, shown(pending));
    expect(document.querySelector("[data-zone='pending']")?.textContent).toContain(t.provider.zoneStates.pending);
    expect(screen.getByText(t.provider.pending("Cloudflare"))).toBeTruthy();
  });

  it("checks again when asked, and says so while it reads", async () => {
    const oncheck = vi.fn();
    const { rerender } = render(DnsView, { ...shown(byHand), oncheck });
    await userEvent.setup().click(button(t.check));
    expect(oncheck).toHaveBeenCalled();
    await rerender(shown(byHand, { busy: "check" }));
    expect(button(t.checking).getAttribute("aria-busy")).toBe("true");
    expect((button(t.fixAll(5)) as HTMLButtonElement).disabled).toBe(true);
  });

  it("says when reading again failed, and keeps what it showed with when it was read", () => {
    render(DnsView, shown(byHand, { stale: new ApiError("hub_unreachable", "The service did not answer.", undefined, 0) }));
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(t.stale.title);
    expect(alert.textContent).toContain(t.stale.body(content.time(NOW)));
    expect(statusLine().textContent).toContain(t.status.change(5, 7));
  });

  it("offers sign-in and trying again when the DNS could not be read", async () => {
    const onretry = vi.fn();
    const error = new ApiError("sign_in_required", "Sign in as someone who runs this hub to see its DNS.", "/auth/login?return_to=%2Fcloud%2Fsettings%2Fdns", 401);
    render(DnsView, { view: { kind: "refused", error }, onretry });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(t.refusals.sign_in_required!.title);
    expect(within(alert).getByRole("link", { name: content.goNext }).getAttribute("href")).toBe(error.next);
    await userEvent.setup().click(within(alert).getByRole("button", { name: content.retry }));
    expect(onretry).toHaveBeenCalled();
  });

  it("says it is reading the DNS", () => {
    render(DnsView, { view: { kind: "loading" } });
    expect(screen.getByRole("status").textContent).toBe(t.loading);
  });

  it("has words for every refusal the DNS endpoints declare, and for every role and reading", () => {
    for (const code of [...dnsGet.refusals, ...dnsFix.refusals]) {
      expect(t.refusals[code], code).toBeTruthy();
    }
    for (const role of ["site", "www", "app", "auth", "mcp", "api", "ops", "spaces"]) {
      expect(t.roles[role], role).toBeTruthy();
    }
  });

  it("names no product in its words, so one build serves any brand", () => {
    expect(words.toLowerCase()).not.toContain("devagotchi");
  });
});

describe("the state in one line, and what a fix sends", () => {
  it("counts the addresses that are not right, or says why the provider was not read", () => {
    expect(statusOf(allRight)).toEqual({ kind: "right", of: 7 });
    expect(statusOf(byHand)).toEqual({ kind: "change", wrong: 5, of: 7 });
    expect(statusOf(pending)).toEqual({ kind: "right", of: 7 });
    expect(statusOf(noProvider)).toEqual({ kind: "no_provider" });
    expect(statusOf(unreachable)).toEqual({ kind: "failed" });
  });

  it("counts a replacement's changes only once it is chosen, and sends exactly the hosts listed", () => {
    const hosts = needingFix(byHand);
    expect(hosts.map((host) => host.host)).toEqual(["www.example.com", "app.example.com", "auth.example.com", "mcp.example.com", "ops.example.com"]);
    expect(changesMade(hosts, {})).toBe(3);
    expect(changesMade(hosts, { "app.example.com": true })).toBe(5);
    expect(changesMade(hosts, { "app.example.com": true, "mcp.example.com": true })).toBe(6);
    expect(fixOf(hosts, { "mcp.example.com": true, "auth.example.com": true })).toEqual({
      hosts: ["www.example.com", "app.example.com", "auth.example.com", "mcp.example.com", "ops.example.com"],
      replace: ["mcp.example.com"],
    });
  });

  it("reads again each time the page is seen again, and stops", () => {
    let visibility: DocumentVisibilityState = "visible";
    Object.defineProperty(document, "visibilityState", { configurable: true, get: () => visibility });
    try {
      const read = vi.fn();
      const stop = whenSeenAgain(read);
      visibility = "hidden";
      document.dispatchEvent(new Event("visibilitychange"));
      expect(read).not.toHaveBeenCalled();
      visibility = "visible";
      document.dispatchEvent(new Event("visibilitychange"));
      expect(read).toHaveBeenCalledTimes(1);
      stop();
      document.dispatchEvent(new Event("visibilitychange"));
      expect(read).toHaveBeenCalledTimes(1);
    } finally {
      delete (document as { visibilityState?: unknown }).visibilityState;
    }
  });
});
