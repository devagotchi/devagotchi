<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import OverviewView from "./OverviewView.svelte";
  import { asStaff, console, dnsAppElsewhere, dnsRight, empty, freshService, notFound, readyService, unmetered, usage } from "../../fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Operator/Overview",
    component: OverviewView,
  });
</script>

<Story name="Loading" asChild>
  <OverviewView view={{ kind: "loading" }} />
</Story>

<Story name="A month of use" asChild>
  <OverviewView view={{ kind: "shown", console, usage }} />
</Story>

<Story name="Just claimed: the steps to get ready" asChild>
  <OverviewView view={{ kind: "shown", console: empty, usage: unmetered, service: freshService }} />
</Story>

<Story name="Ready on its own domain" asChild>
  <OverviewView view={{ kind: "shown", console, usage, service: readyService, dns: dnsRight }} />
</Story>

<Story name="On its own domain with an address to fix" asChild>
  <OverviewView view={{ kind: "shown", console, usage, service: readyService, dns: dnsAppElsewhere }} />
</Story>

<Story name="As staff" asChild>
  <OverviewView view={{ kind: "shown", console: asStaff, usage }} />
</Story>

<Story name="No customers yet" asChild>
  <OverviewView view={{ kind: "shown", console: empty, usage: unmetered }} />
</Story>

<Story name="Not staff" asChild>
  <OverviewView view={{ kind: "refused", error: notFound }} />
</Story>
