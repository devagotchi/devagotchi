<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { ArrowRight, Bell, Check, Pencil, Rocket, Trash2, X } from "@lucide/svelte";
  import Button from "./Button.svelte";
  import { meta } from "./Button.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Button",
    component: Button,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const tones = Object.keys(meta.variants.tone.values) as Array<keyof typeof meta.variants.tone.values>;
  const emphases = Object.keys(meta.variants.emphasis.values) as Array<keyof typeof meta.variants.emphasis.values>;
  const said = meta.variants.interaction.values;
</script>

<script lang="ts">
  let notifications = $state(true);
  let pinned = $state(false);
</script>

<Story name="Every variant" asChild>
  {#each emphases as emphasis (emphasis)}
    <p class="row">
      {#each tones as tone (tone)}
        <Button {tone} {emphasis} icon={Check}>{tone} {emphasis}</Button>
      {/each}
    </p>
  {/each}
</Story>

<Story name="Tap: an ordinary action" asChild>
  <p class="said">{said.tap}</p>
  <p class="row">
    <Button icon={Pencil}>Edit</Button>
    <Button emphasis="quiet" icon={X}>Dismiss</Button>
    <Button tone="accent" icon={Check}>Approve</Button>
  </p>
</Story>

<Story name="Commit: the one main action" asChild>
  <p class="said">{said.commit}</p>
  <p class="row">
    <Button tone="accent" emphasis="solid" icon={Rocket}>Deploy</Button>
    <Button tone="accent" emphasis="solid" icon={ArrowRight} iconAt="end">Continue</Button>
  </p>
</Story>

<Story name="Go: going somewhere" asChild>
  <p class="said">{said.go}</p>
  <p class="row">
    <Button tone="accent" emphasis="quiet" interaction="go" icon={ArrowRight} iconAt="end">Next step</Button>
    <Button interaction="go" icon={ArrowRight} iconAt="end">Open the machine</Button>
  </p>
</Story>

<Story name="Toggle: on or off" asChild>
  <p class="said">{said.toggle}</p>
  <p class="row">
    <Button icon={Bell} pressed={notifications} onclick={() => (notifications = !notifications)}>Notifications</Button>
    <Button emphasis="quiet" icon={Check} pressed={pinned} onclick={() => (pinned = !pinned)}>Pinned</Button>
  </p>
</Story>

<Story name="Caution: destroys or refuses" asChild>
  <p class="said">{said.caution}</p>
  <p class="row">
    <Button tone="danger" icon={Trash2}>Delete machine</Button>
    <Button tone="danger" emphasis="solid" icon={X}>Revoke access</Button>
  </p>
</Story>

<Story name="Busy" asChild>
  <Button tone="accent" emphasis="solid" icon={Rocket} busy>Deploying</Button>
</Story>

<Story name="Disabled" asChild>
  <Button disabled icon={Check}>Approve</Button>
</Story>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    margin: 0 0 var(--cl-space-s);
  }

  .said {
    margin: 0 0 var(--cl-space-xs);
    max-inline-size: var(--cl-size-measure);
    font: var(--cl-type-small);
    color: var(--cl-color-text-muted);
  }
</style>
