<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import OverviewView from "./OverviewView.svelte";
  import { asStaff, console, dnsAppElsewhere, dnsRight, empty, freshService, notFound, readyService, unmetered, usage } from "../../fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Operator/Overview",
    component: OverviewView,
  });

  const nav: PageNav = {
    section: "Overview",
    label: "Overview pages",
    tabs: [
      { id: "service", label: "Summary", href: "#summary", current: true },
      { id: "setup", label: "Setup", href: "#setup" },
    ],
  };
</script>

<Story name="Loading" asChild>
  <OverviewView view={{ kind: "loading" }} {nav} />
</Story>

<Story name="A month of use" asChild>
  <OverviewView view={{ kind: "shown", console, usage }} {nav} />
</Story>

<Story name="Just claimed, the built-in account signed in" asChild>
  <OverviewView
    view={{ kind: "shown", console: empty, usage: unmetered, service: freshService }}
    builtin={{ exists: true, username: "admin", created_at: 1_800_000_000, sign_ins: [1_800_003_000, 1_800_000_060], reset: "devagotchi hub builtin-password --password-stdin" }}
    now={1_800_003_600}
    {nav}
  />
</Story>

<Story name="Just claimed, setup to finish" asChild>
  <OverviewView view={{ kind: "shown", console: empty, usage: unmetered, service: freshService }} {nav} />
</Story>

<Story name="Ready on its own domain" asChild>
  <OverviewView view={{ kind: "shown", console, usage, service: readyService, dns: dnsRight }} {nav} />
</Story>

<Story name="On its own domain with an address to fix" asChild>
  <OverviewView view={{ kind: "shown", console, usage, service: readyService, dns: dnsAppElsewhere }} {nav} />
</Story>

<Story name="As staff" asChild>
  <OverviewView view={{ kind: "shown", console: asStaff, usage }} {nav} />
</Story>

<Story name="As Support without the usage" asChild>
  <OverviewView view={{ kind: "shown", console, service: readyService, dns: dnsRight }} {nav} />
</Story>

<Story name="With the usage alone" asChild>
  <OverviewView view={{ kind: "shown", usage, service: readyService, dns: dnsRight }} {nav} />
</Story>

<Story name="No customers yet" asChild>
  <OverviewView view={{ kind: "shown", console: empty, usage: unmetered }} {nav} />
</Story>

<Story name="Not staff" asChild>
  <OverviewView view={{ kind: "refused", error: notFound }} {nav} />
</Story>
