<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import ErrorsView from "./ErrorsView.svelte";
  import { day, notYet, quiet, refused, searched } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Cloud Admin/Service errors", component: ErrorsView });

  const nav: PageNav = {
    section: "Service",
    label: "Service pages",
    tabs: [
      { id: "health", label: "Health", href: "#health" },
      { id: "errors", label: "Errors", href: "#errors", current: true },
      { id: "request", label: "A request", href: "#request" },
      { id: "diagnostics", label: "Diagnostics", href: "#diagnostics" },
    ],
  };
</script>

<Story name="A day of errors" args={{ view: { kind: "shown", answer: day }, hours: 24, nav }} />
<Story name="Nothing refused" args={{ view: { kind: "shown", answer: quiet }, hours: 1, nav }} />
<Story name="One request" args={{ view: { kind: "shown", answer: searched }, hours: 24, request: "r-4bf92f3577b34da6", nav }} />
<Story name="Reading" args={{ view: { kind: "loading" }, hours: 24, nav }} />
<Story name="Refused" args={{ view: { kind: "refused", error: refused }, hours: 24, nav }} />
<Story name="Not available yet" args={{ view: { kind: "refused", error: notYet }, hours: 24, nav }} />
