<!-- MarkdownEditor: a Markdown text with Write and Preview tabs; the preview is the HTML the engine drew for it. Its variants are in MarkdownEditor.variants.ts. -->
<script lang="ts">
  import Field from "../../primitives/Field/Field.svelte";
  import Tabs from "../../primitives/Tabs/Tabs.svelte";
  import { meta, type MarkdownEditorHeight, type MarkdownEditorWords } from "./MarkdownEditor.variants.ts";

  interface Props {
    label: string;
    value?: string;
    hint?: string;
    error?: string;
    html?: string;
    words: MarkdownEditorWords;
    busy?: boolean;
    onpreview?: (value: string) => void;
    height?: MarkdownEditorHeight;
  }

  let { label, value = $bindable(""), hint, error, html, words, busy = false, onpreview, height = meta.variants.height.default }: Props = $props();

  let selected = $state("write");
  const id = $props.id();

  // Choosing Preview asks the engine to draw what is written now.
  let shown = "write";
  $effect(() => {
    if (selected === "preview" && shown !== "preview") onpreview?.(value);
    shown = selected;
  });
</script>

<div class="markdown-editor" data-height={height}>
  <Tabs
    label={words.tabs}
    tabs={[
      { id: "write", label: words.write },
      { id: "preview", label: words.preview },
    ]}
    bind:selected
  >
    {#snippet panel(tab)}
      {#if tab === "write"}
        <Field {label} {hint} {error} multiline bind:value spellcheck="true" />
      {:else}
        <section class="preview" aria-labelledby="{id}-preview" aria-busy={busy}>
          <h2 class="visually-hidden" id="{id}-preview">{words.preview}: {label}</h2>
          <p class="status" role="status">{busy ? words.drawing : ""}</p>
          {#if !busy && value.trim() === ""}
            <p class="empty">{words.empty}</p>
          {:else if !busy && html}
            <!-- eslint-disable-next-line svelte/no-at-html-tags -- the engine drew and escaped this HTML (apps/hub/src/site/content/web/markdown.rs); nothing in it runs, and the page's CSP allows no inline script -->
            <div class="drawn">{@html html}</div>
          {/if}
        </section>
      {/if}
    {/snippet}
  </Tabs>
</div>

<style>
  .markdown-editor {
    display: grid;
    gap: var(--cl-space-2xs);
    min-inline-size: 0;
  }

  /* The text area and the preview keep the same room, so the page does not jump when the tabs
     change. */
  .markdown-editor[data-height="regular"] :is(:global(textarea), .preview) {
    min-block-size: calc(15 * var(--cl-space-s));
  }

  .markdown-editor[data-height="tall"] :is(:global(textarea), .preview) {
    min-block-size: calc(30 * var(--cl-space-s));
  }

  .preview {
    min-inline-size: 0;
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-bg-surface);
    overflow-wrap: anywhere;
  }

  .status,
  .empty {
    color: var(--cl-color-fg-muted);
    margin: 0;
  }

  .status:empty {
    display: none;
  }

  .drawn :global(:is(pre, .table)) {
    overflow-x: auto;
    max-inline-size: 100%;
  }

  .drawn :global(pre) {
    padding: var(--cl-space-xs) var(--cl-space-s);
    border-radius: var(--cl-radius-s);
    background: var(--cl-color-bg-soft);
    font-family: var(--cl-font-mono);
  }

  .drawn :global(img) {
    max-inline-size: 100%;
    block-size: auto;
  }

  .drawn :global(blockquote) {
    margin-inline: 0;
    padding-inline-start: var(--cl-space-s);
    border-inline-start: var(--cl-line-thick) solid var(--cl-color-accent-fg);
  }

  .visually-hidden {
    position: absolute;
    inline-size: 1ch;
    block-size: 1ch;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
