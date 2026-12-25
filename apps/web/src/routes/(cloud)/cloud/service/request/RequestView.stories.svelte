<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import RequestView from "./RequestView.svelte";
  import { failed, notKept, notYet, sampled } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Cloud Admin/Service request", component: RequestView });

  const nav: PageNav = {
    section: "Service",
    label: "Service pages",
    tabs: [
      { id: "health", label: "Health", href: "#health" },
      { id: "errors", label: "Errors", href: "#errors" },
      { id: "request", label: "A request", href: "#request", current: true },
      { id: "diagnostics", label: "Diagnostics", href: "#diagnostics" },
    ],
  };
</script>

<Story name="A failed tool call" args={{ view: { kind: "shown", answer: failed }, nav }} />
<Story name="A sampled read" args={{ view: { kind: "shown", answer: sampled }, nav }} />
<Story name="Which request" args={{ view: { kind: "asking" }, nav }} />
<Story name="Reading" args={{ view: { kind: "loading", id: "r-9f2c41aa08be71d3" }, nav }} />
<Story name="Not kept" args={{ view: { kind: "refused", id: "r-0000000000000000", error: notKept }, nav }} />
<Story name="Not available yet" args={{ view: { kind: "refused", id: "r-9f2c41aa08be71d3", error: notYet }, nav }} />
