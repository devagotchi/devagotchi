<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Switch from "./Switch.svelte";
  import { meta } from "./Switch.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Switch",
    component: Switch,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });
</script>

<script lang="ts">
  let phone = $state(false);
  let signups = $state(true);
  let visits = $state(true);
</script>

<Story name="Off and on" asChild>
  <div class="stack">
    <Switch label="Notifications on this phone" bind:checked={phone} hint="Approvals and machines going offline reach this phone." />
    <Switch label="Sign-up" bind:checked={signups} hint="New people can make an account." />
  </div>
</Story>

<Story name="In a settings group" asChild>
  <div class="stack">
    <Switch label="Count visits" bind:checked={visits} hint="First-party, consented; no cookie until a person agrees." />
    <Switch label="Dev stats" hint="For 24 hours, each call's hops are kept and shown." />
  </div>
</Story>

<Story name="Busy" asChild>
  <div class="stack">
    <Switch label="Notifications on this phone" checked busy hint="Asking the browser…" />
  </div>
</Story>

<Story name="Disabled" asChild>
  <div class="stack">
    <Switch label="Sign-up" checked disabled hint="Pinned by the hub's configuration: change sign_up in hub.json." />
  </div>
</Story>

<style>
  .stack {
    display: grid;
    gap: var(--cl-space-s);
    max-inline-size: var(--cl-size-measure);
  }
</style>
