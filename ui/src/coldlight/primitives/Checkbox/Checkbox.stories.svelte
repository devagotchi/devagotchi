<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Checkbox from "./Checkbox.svelte";
  import { meta } from "./Checkbox.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Checkbox",
    component: Checkbox,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });
</script>

<script lang="ts">
  let app = $state(false);
  let mcp = $state(true);
</script>

<Story name="Unticked and ticked" asChild>
  <div class="stack">
    <Checkbox
      label="Replace what app.example.com points at now"
      bind:checked={app}
      hint="It is a CNAME to preview.example.net, proxied. Replacing it moves app.example.com to this server."
    />
    <Checkbox label="Replace what mcp.example.com points at now" bind:checked={mcp} hint="Its A record is proxied, so the provider's edge answers in place of this server." />
  </div>
</Story>

<Story name="Without a hint" asChild>
  <div class="stack">
    <Checkbox label="Send me a copy" />
  </div>
</Story>

<Story name="Disabled" asChild>
  <div class="stack">
    <Checkbox label="Replace what app.example.com points at now" disabled hint="Only someone who may change the service's settings can choose this." />
  </div>
</Story>

<Story name="Words hidden in a table row" asChild>
  <div class="stack">
    <Checkbox label="Choose acme" words="hidden" />
    <Checkbox label="Choose globex" words="hidden" checked />
  </div>
</Story>

<Story name="Some of several chosen" asChild>
  <div class="stack">
    <Checkbox label="Choose every customer on this page" indeterminate hint="2 of 25 are chosen." />
  </div>
</Story>

<style>
  .stack {
    display: grid;
    gap: var(--cl-space-s);
    max-inline-size: var(--cl-size-measure);
  }
</style>
