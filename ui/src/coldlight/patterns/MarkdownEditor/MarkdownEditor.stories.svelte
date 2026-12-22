<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import MarkdownEditor from "./MarkdownEditor.svelte";
  import { meta, type MarkdownEditorWords } from "./MarkdownEditor.variants.ts";

  const { Story } = defineMeta({
    title: "Patterns/MarkdownEditor",
    component: MarkdownEditor,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const words: MarkdownEditorWords = {
    tabs: "Text: write or preview",
    write: "Write",
    preview: "Preview",
    drawing: "Drawing the preview…",
    empty: "Nothing to preview yet.",
  };

  const text = "## Why\n\nA **first** post, with [a link](https://example.org).\n\n- One\n- Two\n\n```sh\necho hello\n```";
  // As the engine draws that text (content::web::markdown): escaped, nothing in it runs.
  const html =
    '<h2 id="why">Why</h2><p>A <strong>first</strong> post, with <a href="https://example.org">a link</a>.</p><ul><li>One</li><li>Two</li></ul><pre tabindex="0"><code class="language-sh">echo hello</code></pre>';
  const broken = "```\nnever closed";
  const heights = Object.keys(meta.variants.height.values) as Array<keyof typeof meta.variants.height.values>;
</script>

<Story name="Writing" asChild>
  <MarkdownEditor label="Text" hint="Headings, lists, code and the site's pictures." value={text} {html} {words} />
</Story>

<Story name="Every height" asChild>
  {#each heights as height (height)}
    <MarkdownEditor label={`Text, ${height}`} value={text} {html} {words} {height} />
  {/each}
</Story>

<Story name="With a problem" asChild>
  <MarkdownEditor label="Text" value={broken} error="A ``` code block is not closed: end it with a line of ```." {words} />
</Story>

<Story name="Empty" asChild>
  <MarkdownEditor label="Text" value="" {words} />
</Story>
