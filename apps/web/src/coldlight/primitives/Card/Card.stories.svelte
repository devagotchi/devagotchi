<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Badge from "../Badge/Badge.svelte";
  import { typeSets } from "../../tokens/build/fonts.ts";
  import Button from "../Button/Button.svelte";
  import Card from "./Card.svelte";
  import { meta } from "./Card.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Card",
    component: Card,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const emphases = Object.keys(meta.variants.emphasis.values) as Array<keyof typeof meta.variants.emphasis.values>;
</script>

<Story name="Every variant" asChild>
  {#each emphases as emphasis (emphasis)}
    <Card {emphasis} title="A {emphasis} card" description={meta.variants.emphasis.values[emphasis]}>
      <p>Its content.</p>
    </Card>
  {/each}
</Story>

<Story name="With actions" asChild>
  <Card title="office-pc" description="Windows 11 · last seen just now">
    {#snippet actions()}
      <Button>Inspect</Button>
      <Button tone="accent" emphasis="solid">Open</Button>
    {/snippet}
    <p><Badge tone="success">Online</Badge> Two agents running.</p>
  </Card>
</Story>

<Story name="Narrow, with actions" asChild>
  <div style:max-inline-size="30ch">
    <Card title="office-pc" description="Windows 11">
      {#snippet actions()}
        <Button>Inspect</Button>
      {/snippet}
      <p>Two agents running.</p>
    </Card>
  </div>
</Story>

<Story name="Heading level" asChild>
  <h2>Fleet</h2>
  <Card title="Machines" headingLevel={3}>
    <p>The title is an h3, under the section's h2.</p>
  </Card>
</Story>

<Story name="Content only" asChild>
  <Card>
    <p>A card with no title is a plain surface.</p>
  </Card>
</Story>

<Story name="A light and a dark section on one page" asChild>
  <div class="sections">
    {#each ["light", "dark"] as mode (mode)}
      <section class="section" data-mode={mode} aria-label="{mode} section">
        <Card emphasis="raised" title="office-pc" description="Windows 11 · online">
          {#snippet actions()}
            <Button tone="accent" emphasis="solid">Open</Button>
          {/snippet}
          <Badge tone="success">Online</Badge>
        </Card>
      </section>
    {/each}
  </div>
</Story>

<Story name="The same card in each type set" asChild>
  <div class="sections">
    {#each typeSets as set (set.name)}
      <section class="section" data-font={set.name} aria-label="{set.label} type set">
        <Card emphasis="raised" title={set.label} description={set.about}>
          {#snippet actions()}
            <Button tone="accent" emphasis="solid">Open</Button>
          {/snippet}
          <p class="sample">Your AI asked to restart nginx on office-pc at 14:02. 1,284 requests a minute.</p>
          <code class="code">systemctl restart nginx  # Il1 O0</code>
        </Card>
      </section>
    {/each}
  </div>
</Story>

<style>
  /* Each section takes its mode from data-mode and paints its own canvas: the cards inside follow,
     with no colour of their own (ui.md U20). */
  .sections {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(30ch, 1fr));
    gap: var(--cl-space-s);
  }

  .sample {
    margin: 0;
    font: var(--cl-type-body);
  }

  .code {
    font: var(--cl-type-code);
  }

  .section {
    padding: var(--cl-space-m);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-page);
    color: var(--cl-color-fg-default);
  }
</style>
