<!-- HoldingsCard: a customer's machines (the name they gave each, online or not, the system its link said, when it was last seen and joined, its build) and the AI apps connected to their account (when each was last at work, when its session ends), as the engine answered. Draws only. -->
<script lang="ts">
  import type { CustomerApp, CustomerMachine } from "../../../../../api/generated/tenancy.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import List from "#coldlight/primitives/List/List.svelte";
  import { content as t } from "./content.ts";

  interface Props {
    machines: CustomerMachine[];
    apps: CustomerApp[];
  }

  let { machines, apps }: Props = $props();

  function seen(machine: CustomerMachine): string {
    if (machine.online) return t.machines.online;
    return machine.last_seen ? t.machines.seen(t.time(machine.last_seen)) : t.machines.unseen;
  }
</script>

<Card title={t.machines.title}>
  <List items={machines} key={(machine) => machine.name} label={t.machines.title} density="compact">
    {#snippet item(machine)}
      <span class="row">
        <span class="head"><span class="name">{machine.name}</span><Badge tone={machine.online ? "success" : "warning"}>{machine.online ? t.machines.online : t.machines.offline}</Badge></span>
        <span class="note">{[machine.system ? t.machines.system(machine.system) : "", machine.online ? "" : seen(machine), t.machines.joined(t.day(machine.joined_at)), machine.build ? t.machines.build(machine.build) : ""].filter(Boolean).join(" · ")}</span>
      </span>
    {/snippet}
    {#snippet empty()}<p class="note">{t.machines.empty}</p>{/snippet}
  </List>
</Card>

<Card title={t.apps.title}>
  <List items={apps} key={(app) => `${app.name}-${app.active_at}`} label={t.apps.title} density="compact">
    {#snippet item(app)}
      <span class="row">
        <span class="name">{app.name}</span>
        <span class="note">{t.apps.active(t.time(app.active_at))} · {app.ends_at ? t.apps.ends(t.time(app.ends_at)) : t.apps.endsUnused}</span>
      </span>
    {/snippet}
    {#snippet empty()}<p class="note">{t.apps.empty}</p>{/snippet}
  </List>
</Card>

<style>
  .row {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
    align-items: center;
  }

  .name {
    font: var(--cl-type-label);
    overflow-wrap: anywhere;
  }

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }
</style>
