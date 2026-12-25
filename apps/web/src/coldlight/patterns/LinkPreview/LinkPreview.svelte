<!-- LinkPreview: a page as others show its link before anyone opens it: a search engine's result (address, title, description) or a share card (picture, site, title, description). Its variants are in LinkPreview.variants.ts. Draws only. -->
<script lang="ts">
  import { crumbs, hostOf, meta, type LinkPreviewLook } from "./LinkPreview.variants.ts";

  interface Props {
    label: string;
    title: string;
    url: string;
    description: string;
    look?: LinkPreviewLook;
    site?: string;
    image?: string;
  }

  let { label, title, url, description, look = meta.variants.look.default, site, image }: Props = $props();
</script>

<figure class="preview" data-look={look} aria-label={label}>
  {#if look === "card"}
    <div class="picture">
      {#if image}<img src={image} alt="" loading="lazy" />{/if}
    </div>
    <div class="words">
      <p class="host">{hostOf(url)}</p>
      <p class="title">{title}</p>
      <p class="description">{description}</p>
    </div>
  {:else}
    <div class="words">
      {#if site}<p class="site">{site}</p>{/if}
      <p class="crumbs">{crumbs(url)}</p>
      <p class="title">{title}</p>
      <p class="description">{description}</p>
    </div>
  {/if}
</figure>

<style>
  .preview {
    display: grid;
    min-inline-size: 0;
    margin: 0;
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-bg-surface);
    color: var(--cl-color-fg-default);
    overflow: hidden;
  }

  .words {
    display: grid;
    gap: var(--cl-space-3xs);
    min-inline-size: 0;
    padding: var(--cl-space-s);
  }

  p {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .site {
    font: var(--cl-type-label);
  }

  .crumbs,
  .host {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  /* A search engine shows its result's title on one line, cut where it runs out of room. */
  .title {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    font: var(--cl-type-title);
  }

  .description {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-body);
  }

  .preview[data-look="search"] {
    max-inline-size: 60ch;
  }

  .preview[data-look="search"] .title {
    color: var(--cl-color-accent-fg);
  }

  /* A share card: its picture across the top, as wide as the card and about half as tall. */
  .preview[data-look="card"] {
    max-inline-size: 50ch;
  }

  .preview[data-look="card"] .title {
    font: var(--cl-type-label);
  }

  .picture {
    aspect-ratio: 1.91 / 1;
    background: var(--cl-color-bg-soft);
  }

  .picture img {
    display: block;
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }
</style>
