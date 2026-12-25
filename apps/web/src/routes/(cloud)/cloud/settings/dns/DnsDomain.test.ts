// The "Your domain" card on Cloud Admin › Settings › DNS (DnsDomain, inside DnsView): the DNS host
// and the registrar named, why the DNS host, the connect links, a move of the nameservers step by
// step, and the card's own loading and refusal, which never hide the records.
import { render, screen, within } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { ApiError } from "../../../../../api/call.ts";
import type { DnsAnswer } from "../../../../../api/generated/dns.ts";
import { dns as t } from "./content.ts";
import DnsView from "./DnsView.svelte";
import { NOW, allRight, byHandOnly, domainByHand, domainConnect, domainMove, domainReady, noProvider } from "./fixtures.ts";

const shown = (answer: DnsAnswer) => ({ view: { kind: "shown" as const, answer, at: NOW } });
const statusLine = () => document.querySelector<HTMLElement>("[data-status]")!;

describe("DnsView's domain card", () => {
  const card = () => document.querySelector<HTMLElement>("[data-next]")!;

  it("names the DNS host and the registrar, says why the DNS host, and links where to connect it", () => {
    render(DnsView, { ...shown(noProvider), domain: { kind: "shown", answer: domainConnect } });
    expect(card().dataset.next).toBe("connect");
    expect(screen.getByText(t.domain.title("example.com"))).toBeTruthy();
    expect(document.querySelector("[data-host='cloudflare']")?.textContent).toContain("Cloudflare");
    expect(document.querySelector("[data-registrar='godaddy']")?.textContent).toContain("GoDaddy.com, LLC");
    expect(screen.getByText("2027-03-04")).toBeTruthy();
    expect(screen.getByText(domainConnect.why_dns_host!)).toBeTruthy();
    const providers = screen.getByRole("link", { name: t.domain.connect("Cloudflare") });
    expect(providers.getAttribute("href")).toBe(t.paths.providers);
    const token = screen.getByRole("link", { name: domainConnect.dns.host!.connect!.label });
    expect(token.getAttribute("href")).toContain("name=DNS%20for%20example.com");
    expect(token.getAttribute("target")).toBe("_blank");
    expect(token.getAttribute("rel")).toContain("noopener");
  });

  it("offers nothing to do once the DNS host is the provider in use", () => {
    render(DnsView, { ...shown(allRight), domain: { kind: "shown", answer: domainReady } });
    expect(card().dataset.next).toBe("ready");
    expect(screen.queryByRole("link", { name: t.domain.connect("Cloudflare") })).toBeNull();
    expect(screen.getByText(t.domain.states.inUse)).toBeTruthy();
  });

  it("walks a move of the nameservers, each step with its page", () => {
    render(DnsView, { ...shown(noProvider), domain: { kind: "shown", answer: domainMove } });
    expect(card().dataset.next).toBe("move_nameservers");
    const steps = screen.getByRole("list", { name: t.domain.moves.label("Cloudflare") });
    const items = within(steps).getAllByRole("listitem");
    expect(items.map((item) => item.dataset.step)).toEqual(["add", "change", "connect"]);
    const [add, change] = items as [HTMLElement, HTMLElement, HTMLElement];
    expect(within(add).getByRole("link").getAttribute("href")).toContain("dash.cloudflare.com");
    expect(within(change).getByRole("link").getAttribute("href")).toBe("https://account.squarespace.com/domains");
    expect(change.textContent).toContain(t.domain.moves.change("Squarespace Domains II LLC", "Cloudflare"));
  });

  it("says an adapter not yet released is set by hand, and offers the move", () => {
    render(DnsView, { ...shown(byHandOnly), domain: { kind: "shown", answer: domainByHand } });
    expect(card().dataset.next).toBe("by_hand");
    expect(screen.getByText(t.domain.states.byHand)).toBeTruthy();
    expect(screen.getByRole("list", { name: t.domain.moves.label("Cloudflare") })).toBeTruthy();
  });

  it("says while it reads, and when it could not, without hiding the records", () => {
    const { unmount } = render(DnsView, { ...shown(allRight), domain: { kind: "loading" } });
    expect(screen.getByText(t.domain.loading)).toBeTruthy();
    unmount();
    render(DnsView, { ...shown(allRight), domain: { kind: "refused", error: new ApiError("issuer_unavailable", "Try again.", undefined, 503) } });
    expect(screen.getByText(t.domain.refused)).toBeTruthy();
    expect(statusLine().dataset.status).toBe("right");
  });
});
