<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import SearchView from "./SearchView.svelte";
  import { fixtures } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Cloud Admin/Site search", component: SearchView });

  const nav: PageNav = {
    section: "Site",
    label: "Site pages",
    tabs: [
      { id: "pages", label: "Pages", href: "#pages" },
      { id: "search", label: "Search", href: "#search", current: true },
    ],
  };
</script>

<Story name="Reading" args={{ view: { kind: "loading" }, nav }} />
<Story name="As it ships" args={{ view: { kind: "shown", answer: fixtures.ships }, nav }} />
<Story name="Codes kept and a page needing attention" args={{ view: { kind: "shown", answer: fixtures.attention }, nav }} />
<Story name="Codes typed not saved" args={{ view: { kind: "shown", answer: fixtures.ships }, nav, start: { google: "a1B2c3D4e5F6g7H8i9J0_k-LmNoPqRsTuVwXyZ01234", bing: "" } }} />
<Story name="Saving" args={{ view: { kind: "shown", answer: fixtures.ships, saving: true }, nav }} />
<Story name="Saved" args={{ view: { kind: "shown", answer: fixtures.attention, saved: fixtures.saved }, nav }} />
<Story name="A code refused" args={{ view: { kind: "shown", answer: fixtures.ships, error: fixtures.invalid }, nav }} />
<Story name="Read only" args={{ view: { kind: "shown", answer: fixtures.readOnly }, nav }} />
<Story name="Refused" args={{ view: { kind: "refused", error: fixtures.notFound }, nav }} />
<Story name="The store is away" args={{ view: { kind: "refused", error: fixtures.store }, nav }} />
