<!-- /cloud/overview/service: Overview's Summary, the service at a glance. Reads the console, what everyone used over a range of days, the service and its DNS through the generated client, together (OverviewView); the DNS only feeds how far setup is (the domain's step), so a DNS that cannot be read leaves that step to do rather than the page refused. The customers and the usage are each shown by the engine's own answer to this viewer (`permitted`): a role without one of them opens the page without that tile. A new range reads usage again. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { dnsGet, type DnsAnswer } from "../../../../../api/generated/dns.ts";
  import { identityBuiltinGet, type BuiltinAnswer } from "../../../../../api/generated/identity.ts";
  import { tenancyConsoleGet, tenancyServiceGet, tenancyUsageGet } from "../../../../../api/generated/tenancy.ts";
  import type { DomainMeta } from "../../../../(app)/domain.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "../../content.ts";
  import { permitted, type OverviewState } from "../../state.ts";
  import OverviewView from "./OverviewView.svelte";

  let view = $state<OverviewState>({ kind: "loading" });
  /** The built-in account (ADR 0020): extra, so a refusal leaves the overview as it is. */
  let builtin = $state<BuiltinAnswer | undefined>();
  const nav = pageNav();
  // Whether this edition has Billing: a domain folder of the app like any other (ui.md U3).
  const billing = Object.keys(import.meta.glob<{ meta: DomainMeta }>("../../*/meta.ts", { eager: true })).some((path) =>
    path.startsWith("../../billing/"),
  );

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  /** The DNS as first read: a new range of days does not ask the DNS provider again. */
  const readDns = (days?: number): Promise<DnsAnswer | undefined> =>
    days === undefined || view.kind !== "shown" ? call(dnsGet, undefined).catch(() => undefined) : Promise.resolve(view.dns);

  async function load(days?: number) {
    try {
      const [console, usage, service, dns] = await Promise.all([
        permitted(call(tenancyConsoleGet, undefined)),
        permitted(call(tenancyUsageGet, { days: days ?? null })),
        call(tenancyServiceGet, undefined),
        readDns(days),
      ]);
      view = { kind: "shown", console, usage, service, dns };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function retry() {
    view = { kind: "loading" };
    await load();
  }

  function next(path: string) {
    window.location.assign(path);
  }

  onMount(() => {
    void load();
    call(identityBuiltinGet, undefined)
      .then((answer) => (builtin = answer))
      .catch(() => {});
  });
</script>

<svelte:head>
  <title>{content.overview.title} · {content.title}</title>
</svelte:head>

<OverviewView {view} {billing} {builtin} nav={nav()} onrange={(days) => void load(days)} onretry={retry} onnext={next} />
