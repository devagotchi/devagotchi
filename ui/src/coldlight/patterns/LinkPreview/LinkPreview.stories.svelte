<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import LinkPreview from "./LinkPreview.svelte";
  import { meta } from "./LinkPreview.variants.ts";

  const { Story } = defineMeta({
    title: "Patterns/LinkPreview",
    component: LinkPreview,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const page = {
    title: "About · Acme Relay",
    url: "https://acme.example/about",
    description: "Who Acme Relay is for, what it does today, and who runs it.",
  };
  /** A picture of a share card's shape, drawn here so the story loads nothing. */
  const picture = `data:image/svg+xml,${encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 630"><rect width="1200" height="630" fill="#ccfc93"/><circle cx="600" cy="315" r="160" fill="#2f5d16"/></svg>')}`;
  const long = {
    title: "A title that runs on well past what a search engine shows on one line of its results",
    url: "https://acme.example/guides/connect-an-ai-to-your-own-server",
    description:
      "A description at its full length: what a search engine shows under the title, which is about as much as two lines of a result hold before it is cut short.",
  };
</script>

<Story name="Every variant" asChild>
  <LinkPreview look="search" label="How a search engine shows it" site="Acme Relay" {...page} />
  <LinkPreview look="card" label="How a share card shows it" image={picture} {...page} />
</Story>

<Story name="A search result" asChild>
  <LinkPreview label="How a search engine shows it" site="Acme Relay" {...page} />
</Story>

<Story name="A long title and description" asChild>
  <LinkPreview look="search" label="How a search engine shows it" site="Acme Relay" {...long} />
  <LinkPreview look="card" label="How a share card shows it" {...long} />
</Story>

<Story name="A card without a picture" asChild>
  <LinkPreview look="card" label="How a share card shows it" {...page} />
</Story>
