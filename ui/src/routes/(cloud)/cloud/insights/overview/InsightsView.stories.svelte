<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { ApiError } from "../../../../../api/call.ts";
  import InsightsView from "./InsightsView.svelte";
  import { noCustomers, off, quiet, suppressed, week } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Cloud Admin/Activity", component: InsightsView });

  const nav: PageNav = { section: "Activity", label: "Activity pages", tabs: [{ id: "overview", label: "Visitors and sign-ups", href: "#overview", current: true }] };
  const notPermitted = new ApiError("not_permitted", "Your role does not include insights:read.", "/cloud", 403);
</script>

<Story name="A week of the service" args={{ view: { kind: "shown", answer: week }, days: 7, nav }} />
<Story name="Groups too small to show" args={{ view: { kind: "shown", answer: suppressed }, days: 7, nav }} />
<Story name="Without each space" args={{ view: { kind: "shown", answer: noCustomers }, days: 7, nav }} />
<Story name="Nothing counted yet" args={{ view: { kind: "shown", answer: quiet }, days: 7, nav }} />
<Story name="No measurements kept" args={{ view: { kind: "shown", answer: off }, days: 30, nav }} />
<Story name="Reading" args={{ view: { kind: "loading" }, days: 30, nav }} />
<Story name="Refused" args={{ view: { kind: "refused", error: notPermitted }, days: 30, nav }} />
