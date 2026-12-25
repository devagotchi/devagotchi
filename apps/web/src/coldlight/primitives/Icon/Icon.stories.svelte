<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { ArrowRight, Check, Power, Trash2 } from "@lucide/svelte";
  import Icon from "./Icon.svelte";
  import { meta } from "./Icon.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Icon",
    component: Icon,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });
</script>

<Story name="Beside words, in their colour" asChild>
  <p class="row"><Icon of={Check} /> Saved</p>
  <p class="row accent"><Icon of={ArrowRight} /> Next step</p>
  <p class="row danger"><Icon of={Trash2} /> Delete</p>
  <p class="row"><Icon of={Power} label="Turned on" /></p>
</Story>

<style>
  .row {
    display: flex;
    gap: var(--cl-space-2xs);
    align-items: center;
    margin: 0 0 var(--cl-space-xs);
    font: var(--cl-type-label);
  }

  .accent {
    color: var(--cl-color-accent-fg);
  }

  .danger {
    color: var(--cl-color-danger-fg);
  }
</style>
