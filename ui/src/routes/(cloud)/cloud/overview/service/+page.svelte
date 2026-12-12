<!-- /cloud/overview/service: the service at a glance. Reads the console and what everyone used over a range of days through the generated client, together (OverviewView); a new range reads usage again. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { tenancyConsoleGet, tenancyServiceGet, tenancyUsageGet } from "../../../../../api/generated/tenancy.ts";
  import type { DomainMeta } from "../../../../(app)/domain.ts";
  import { content } from "../../content.ts";
  import type { OverviewState } from "../../state.ts";
  import OverviewView from "./OverviewView.svelte";

  let view = $state<OverviewState>({ kind: "loading" });
  // Whether this edition has Billing: a domain folder of the app like any other (ui.md U3).
  const billing = Object.keys(import.meta.glob<{ meta: DomainMeta }>("../../*/meta.ts", { eager: true })).some((path) =>
    path.startsWith("../../billing/"),
  );

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load(days?: number) {
    try {
      const [console, usage, service] = await Promise.all([
        call(tenancyConsoleGet, undefined),
        call(tenancyUsageGet, { days: days ?? null }),
        call(tenancyServiceGet, undefined),
      ]);
      view = { kind: "shown", console, usage, service };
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

  onMount(() => void load());
</script>

<svelte:head>
  <title>{content.overview.title} · {content.title}</title>
</svelte:head>

<OverviewView {view} {billing} onrange={(days) => void load(days)} onretry={retry} onnext={next} />
