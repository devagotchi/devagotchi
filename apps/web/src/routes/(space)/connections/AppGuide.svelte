<!-- AppGuide: how an app's server code (a Lovable app's server function or Edge Function) calls a connection through this hub with its own API key, with snippets that hold placeholders and never a key. -->
<script lang="ts">
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import { content } from "./content.ts";

  interface Props {
    /** Where an app calls a connection on this hub, from the engine's answer. */
    callUrl: string;
    /** Where a person makes the app's API key, from the engine's answer. */
    keysUrl: string;
  }

  let { callUrl, keysUrl }: Props = $props();
</script>

<Card title={content.guide.title} headingLevel={2}>
  <p class="body">{content.guide.intro}</p>
  <ol class="steps">
    {#each content.guide.steps as step, index (index)}
      <li>{step}</li>
    {/each}
  </ol>
  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own keys page, from the engine's answer -->
  <a class="link" href={keysUrl}>{content.guide.keys}</a>
  <h3 class="heading">{content.guide.serverFunction}</h3>
  <Code
    code={content.guide.serverFunctionCode(callUrl)}
    language="ts"
    copyLabel={content.guide.copy}
    copiedLabel={content.guide.copied}
    copyFailedLabel={content.guide.copyFailed}
  />
  <h3 class="heading">{content.guide.edgeFunction}</h3>
  <Code
    code={content.guide.edgeFunctionCode(callUrl)}
    language="ts"
    copyLabel={content.guide.copy}
    copiedLabel={content.guide.copied}
    copyFailedLabel={content.guide.copyFailed}
  />
</Card>

<style>
  .body {
    margin: 0;
  }

  .steps {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding-inline-start: var(--cl-space-m);
  }

  .heading {
    margin: 0;
    font: var(--cl-type-label);
  }

  .link {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--cl-size-target);
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
  }
</style>
