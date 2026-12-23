<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import DiagnosticsView from "./DiagnosticsView.svelte";
  import { busy, notYet, paused, readOnly, refused, tooLong } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Cloud Admin/Service diagnostics", component: DiagnosticsView });

  const nav: PageNav = {
    section: "Service",
    label: "Service pages",
    tabs: [
      { id: "health", label: "Health", href: "#health" },
      { id: "errors", label: "Errors", href: "#errors" },
      { id: "request", label: "A request", href: "#request" },
      { id: "diagnostics", label: "Diagnostics", href: "#diagnostics", current: true },
    ],
  };
</script>

<Story name="Levels turned up" args={{ view: { kind: "shown", levels: busy, outcome: { kind: "done", recorded: "observe.debug_on level 3 for the whole hub until 2026-12-23T15:30:00Z" } }, nav }} />
<Story name="Nothing turned up" args={{ view: { kind: "shown", levels: readOnly }, nav }} />
<Story name="Sending paused" args={{ view: { kind: "shown", levels: paused, outcome: { kind: "refused", error: tooLong } }, nav }} />
<Story name="Changing" args={{ view: { kind: "shown", levels: busy, changing: true }, nav }} />
<Story name="Reading" args={{ view: { kind: "loading" }, nav }} />
<Story name="Refused" args={{ view: { kind: "refused", error: refused }, nav }} />
<Story name="Not available yet" args={{ view: { kind: "refused", error: notYet }, nav }} />
