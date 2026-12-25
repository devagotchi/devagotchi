<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { SitePagesAnswer } from "../../../../../api/generated/site.ts";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import PagesView from "./PagesView.svelte";
  import { fixtures } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Cloud Admin/Site pages", component: PagesView });

  const nav: PageNav = {
    section: "Site",
    label: "Site pages",
    tabs: [
      { id: "pages", label: "Pages", href: "#pages", current: true },
      { id: "search", label: "Search", href: "#search" },
    ],
  };

  /** The site's pictures drawn here, so a story loads nothing from a hub. */
  const picture = `data:image/svg+xml,${encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 630"><rect width="1200" height="630" fill="#ccfc93"/><circle cx="600" cy="315" r="160" fill="#2f5d16"/></svg>')}`;
  const drawn = (answer: SitePagesAnswer): SitePagesAnswer => ({ ...answer, pictures: answer.pictures.map((each) => ({ ...each, url: picture })) });
  const own = drawn(fixtures.own);
  const changed = drawn(fixtures.changed);
  const readOnly = drawn(fixtures.readOnly);
  const long = {
    title: "Run your AI on your own servers, with approvals on your phone, today",
    description: "Connect your AI apps to your own servers.",
    image: "icon-512.png",
    indexed: true,
  };
</script>

<Story name="Reading" args={{ view: { kind: "loading" }, nav }} />
<Story name="As the site writes them" args={{ view: { kind: "shown", answer: own }, nav }} />
<Story name="Some pages changed" args={{ view: { kind: "shown", answer: changed }, nav }} />
<Story name="A page open" args={{ view: { kind: "shown", answer: changed, open: "landing" }, nav }} />
<Story name="A page with the sites words open" args={{ view: { kind: "shown", answer: own, open: "about" }, nav }} />
<Story name="Typed past its limit" args={{ view: { kind: "shown", answer: own, open: "about" }, nav, start: long }} />
<Story name="Saving" args={{ view: { kind: "shown", answer: changed, open: "landing", busy: "save" }, nav }} />
<Story name="Saved" args={{ view: { kind: "shown", answer: changed, open: "landing", done: { change: "save", recorded: fixtures.saved } }, nav }} />
<Story name="Back to the sites words" args={{ view: { kind: "shown", answer: own, done: { change: "restore", recorded: "Gave / the site's own words for search again" } }, nav }} />
<Story name="Too long refused" args={{ view: { kind: "shown", answer: own, open: "about", error: { change: "save", error: fixtures.tooLong } }, nav }} />
<Story name="Read only" args={{ view: { kind: "shown", answer: readOnly, open: "terms" }, nav }} />
<Story name="Not permitted" args={{ view: { kind: "shown", answer: readOnly, open: "landing", error: { change: "save", error: fixtures.notPermitted } }, nav }} />
<Story name="Refused" args={{ view: { kind: "refused", error: fixtures.notFound }, nav }} />
<Story name="The store is away" args={{ view: { kind: "refused", error: fixtures.store }, nav }} />
