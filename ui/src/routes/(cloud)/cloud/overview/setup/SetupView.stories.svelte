<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import SetupView from "./SetupView.svelte";
  import { dnsAppElsewhere, dnsRight, freshService, notFound, readyService } from "../../fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Operator/Setup",
    component: SetupView,
  });

  const nav: PageNav = {
    section: "Overview",
    label: "Overview pages",
    tabs: [
      { id: "service", label: "Summary", href: "#summary" },
      { id: "setup", label: "Setup", href: "#setup", current: true },
    ],
  };
</script>

<Story name="Loading" asChild>
  <SetupView view={{ kind: "loading" }} {nav} />
</Story>

<Story name="Just claimed" asChild>
  <SetupView view={{ kind: "shown", service: freshService }} {nav} />
</Story>

<Story name="With Billing" asChild>
  <SetupView view={{ kind: "shown", service: freshService }} billing {nav} />
</Story>

<Story name="Ready on its own domain" asChild>
  <SetupView view={{ kind: "shown", service: readyService, dns: dnsRight }} {nav} />
</Story>

<Story name="An address to fix" asChild>
  <SetupView view={{ kind: "shown", service: readyService, dns: dnsAppElsewhere }} {nav} />
</Story>

<Story name="Not staff" asChild>
  <SetupView view={{ kind: "refused", error: notFound }} {nav} />
</Story>
