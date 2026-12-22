<!-- /cloud/overview/setup: the steps that get the service ready. Reads the service and its DNS through the generated client, together (SetupView); the DNS only feeds the domain's step, so a DNS that cannot be read leaves that step to do rather than the page refused. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { dnsGet } from "../../../../../api/generated/dns.ts";
  import { tenancyServiceGet } from "../../../../../api/generated/tenancy.ts";
  import type { DomainMeta } from "../../../../(app)/domain.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "../../content.ts";
  import type { SetupState } from "../../state.ts";
  import SetupView from "./SetupView.svelte";

  let view = $state<SetupState>({ kind: "loading" });
  const nav = pageNav();
  // Whether this edition has Billing: a domain folder of the app like any other (ui.md U3).
  const billing = Object.keys(import.meta.glob<{ meta: DomainMeta }>("../../*/meta.ts", { eager: true })).some((path) =>
    path.startsWith("../../billing/"),
  );

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      const [service, dns] = await Promise.all([call(tenancyServiceGet, undefined), call(dnsGet, undefined).catch(() => undefined)]);
      view = { kind: "shown", service, dns };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  function next(path: string) {
    window.location.assign(path);
  }

  onMount(() => void load());
</script>

<svelte:head>
  <title>{content.setup.title} · {content.title}</title>
</svelte:head>

<SetupView {view} {billing} nav={nav()} onnext={next} onretry={load} />
