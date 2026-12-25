<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import DatabaseView from "./DatabaseView.svelte";
  import { emptyVault, healthy, kept, nextStart, noVector, notPermitted, refused, strained, unavailable } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Cloud Admin/Database", component: DatabaseView });

  const nav: PageNav = {
    section: "Settings",
    label: "Settings pages",
    tabs: [
      { id: "service", label: "Service", href: "#service" },
      { id: "providers", label: "Providers", href: "#providers" },
      { id: "updates", label: "Updates", href: "#updates" },
      { id: "database", label: "Database", href: "#database", current: true },
    ],
  };
</script>

<Story name="Healthy with pgvector and its vault" args={{ view: { kind: "shown", answer: healthy }, vault: { kind: "shown", answer: kept }, nav }} />
<Story name="No pgvector on this server" args={{ view: { kind: "shown", answer: noVector }, vault: { kind: "shown", answer: kept }, nav }} />
<Story name="The service may not add pgvector" args={{ view: { kind: "shown", answer: notPermitted }, vault: { kind: "shown", answer: kept }, nav }} />
<Story name="pgvector at the next start" args={{ view: { kind: "shown", answer: nextStart }, vault: { kind: "shown", answer: emptyVault }, nav }} />
<Story name="Crowded read only and ahead" args={{ view: { kind: "shown", answer: strained }, vault: { kind: "shown", answer: kept }, nav }} />
<Story name="Nothing kept locked yet" args={{ view: { kind: "shown", answer: healthy }, vault: { kind: "shown", answer: emptyVault }, nav }} />
<Story name="Reading" args={{ view: { kind: "loading" }, vault: { kind: "loading" }, nav }} />
<Story name="Refused" args={{ view: { kind: "refused", error: refused }, vault: { kind: "refused", error: refused }, nav }} />
<Story name="The vault could not be read" args={{ view: { kind: "shown", answer: healthy }, vault: { kind: "refused", error: unavailable }, nav }} />
