<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import ModulesView from "./ModulesView.svelte";
  import { byRules, failing, none, readOnly, refused, turnedOff, unsaved, working } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Cloud Admin/Service modules", component: ModulesView });

  const nav: PageNav = {
    section: "Service",
    label: "Service pages",
    tabs: [
      { id: "health", label: "Health", href: "#health" },
      { id: "modules", label: "Modules", href: "#modules", current: true },
      { id: "errors", label: "Errors", href: "#errors" },
      { id: "request", label: "A request", href: "#request" },
      { id: "diagnostics", label: "Diagnostics", href: "#diagnostics" },
    ],
  };
</script>

<Story name="Every module" args={{ view: { kind: "shown", answer: working }, nav }} />
<Story name="Turned off" args={{ view: { kind: "shown", answer: turnedOff, outcome: { kind: "done", title: "Connections", on: false } }, nav }} />
<Story name="Not working" args={{ view: { kind: "shown", answer: failing }, nav }} />
<Story name="Decided by rules" args={{ view: { kind: "shown", answer: byRules }, nav }} />
<Story name="Read only" args={{ view: { kind: "shown", answer: readOnly }, nav }} />
<Story name="Changing" args={{ view: { kind: "shown", answer: working, changing: "connections" }, nav }} />
<Story name="Change refused" args={{ view: { kind: "shown", answer: working, outcome: { kind: "refused", error: unsaved } }, nav }} />
<Story name="None" args={{ view: { kind: "shown", answer: none }, nav }} />
<Story name="Reading" args={{ view: { kind: "loading" }, nav }} />
<Story name="Refused" args={{ view: { kind: "refused", error: refused }, nav }} />
