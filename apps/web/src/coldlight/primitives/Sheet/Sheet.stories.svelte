<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Button from "../Button/Button.svelte";
  import Sheet from "./Sheet.svelte";
  import { meta } from "./Sheet.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Sheet",
    component: Sheet,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const machines = ["office-pc", "build-box", "laptop", "garage-pi", "studio-mac", "nas", "media-pc", "spare-vm", "test-rig", "old-tower"];
  let closedOpen = $state(false);
</script>

<Story name="Open" asChild>
  <Sheet open title="Go to" description="Every place you can open." closeLabel="Close">
    <ul class="rows">
      {#each ["Home", "Asks", "Add a machine"] as place (place)}
        <li><Button>{place}</Button></li>
      {/each}
    </ul>
  </Sheet>
</Story>

<Story name="Holding more than fits" asChild>
  <Sheet open title="Your machines" closeLabel="Close">
    <ul class="rows">
      {#each machines as name (name)}
        <li class="row">{name}</li>
      {/each}
    </ul>
  </Sheet>
</Story>

<Story name="Closed, with its trigger" asChild>
  <Button onclick={() => (closedOpen = true)}>Open the sheet</Button>
  <Sheet bind:open={closedOpen} title="Go to" closeLabel="Close">
    <p>Drag its top down, press Escape, tap outside it or press Close.</p>
  </Sheet>
</Story>

<Story name="From the end edge" asChild>
  <Sheet open side="end" title="acme" description="On Pro since 2026-11-02, paid monthly." closeLabel="Close">
    <dl class="facts">
      <div><dt>Plan</dt><dd>Pro</dd></div>
      <div><dt>Signed up</dt><dd>2026-10-14, from a search</dd></div>
      <div><dt>Machines</dt><dd>3, all online</dd></div>
      <div><dt>Calls this month</dt><dd>12,480</dd></div>
    </dl>
    <Button tone="accent" emphasis="solid">Change plan</Button>
  </Sheet>
</Story>

<Story name="From the end edge right to left" asChild>
  <div dir="rtl" lang="ar">
    <Sheet open side="end" title="أكمي" description="على الخطة الاحترافية منذ 2026-11-02." closeLabel="إغلاق">
      <p>تظهر التفاصيل من الحافة اليسرى.</p>
    </Sheet>
  </div>
</Story>

<style>
  .facts {
    display: grid;
    gap: var(--cl-space-xs);
    margin: 0;
  }

  .facts div {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .facts dt {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .facts dd {
    margin: 0;
  }

  .rows {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .row {
    display: flex;
    align-items: center;
    min-block-size: var(--cl-size-target);
    border-block-end: var(--cl-line-thin) solid var(--cl-color-border-default);
    font: var(--cl-type-label);
  }
</style>
