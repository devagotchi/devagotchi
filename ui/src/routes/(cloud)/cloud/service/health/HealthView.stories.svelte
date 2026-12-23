<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import HealthView from "./HealthView.svelte";
  import { busy, elsewhere, fresh, notYet, refused } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Cloud Admin/Service health", component: HealthView });

  const nav: PageNav = {
    section: "Service",
    label: "Service pages",
    tabs: [
      { id: "health", label: "Health", href: "#health", current: true },
      { id: "errors", label: "Errors", href: "#errors" },
      { id: "request", label: "A request", href: "#request" },
      { id: "diagnostics", label: "Diagnostics", href: "#diagnostics" },
    ],
  };
</script>

<Story name="A busy day" args={{ view: { kind: "shown", answer: busy }, hours: 24, nav }} />
<Story name="Nothing measured yet" args={{ view: { kind: "shown", answer: fresh }, hours: 1, nav }} />
<Story name="Another platform and minutes lost" args={{ view: { kind: "shown", answer: elsewhere }, hours: 24, nav }} />
<Story name="Reading" args={{ view: { kind: "loading" }, hours: 24, nav }} />
<Story name="Refused" args={{ view: { kind: "refused", error: refused }, hours: 24, nav }} />
<Story name="Not available yet" args={{ view: { kind: "refused", error: notYet }, hours: 24, nav }} />
