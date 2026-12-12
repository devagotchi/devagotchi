<!-- Waiting: the machines asking to join that this person asked to add (machines_waiting_get), first on Home: each one's name, when its request ends, and a field for the code the machine shows, which approves it (machines_approve). The code is checked against the machine's own, so only the machine in front of the person joins. -->
<script lang="ts">
  import type { ApiError } from "../../../api/call.ts";
  import type { MachineWaiting } from "../../../api/generated/machines.ts";
  import Visual from "#coldlight/blocks/Visual/Visual.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Pulse from "#coldlight/primitives/Pulse/Pulse.svelte";
  import { content } from "./content.ts";

  interface Props {
    waiting: MachineWaiting[];
    now: number;
    busy?: boolean;
    error?: ApiError;
    onapprove?: (code: string) => void;
  }

  let { waiting, now, busy = false, error, onapprove }: Props = $props();

  const t = content.waiting;
  let codes = $state<Record<string, string>>({});

  function approve(event: SubmitEvent, name: string) {
    event.preventDefault();
    const code = (codes[name] ?? "").trim();
    if (code) onapprove?.(code);
  }
</script>

<Card title={t.title} emphasis="raised">
  {#if error}
    <Notice tone="danger" title={t.title} live>{error.message}</Notice>
  {/if}
  <ul class="list">
    {#each waiting as machine (machine.name)}
      <li class="machine" data-machine={machine.name}>
        <Visual kind="machine" size="small" />
        <div class="words">
          <strong>{t.asks(machine.name)}</strong>
          <span class="small">{t.body}</span>
          <Pulse label={t.ends(content.ago(new Date(machine.expires_at * 1000).toISOString(), now))} tone="pending" />
        </div>
        <form class="approve" onsubmit={(event) => approve(event, machine.name)}>
          <Field label={t.code} width="fit" autocomplete="off" required bind:value={() => codes[machine.name] ?? "", (value) => (codes[machine.name] = String(value ?? ""))} />
          <Button tone="accent" type="submit" {busy}>{t.approve}</Button>
        </form>
      </li>
    {/each}
  </ul>
</Card>

<style>
  .list {
    display: grid;
    gap: var(--cl-space-s);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .machine {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    gap: var(--cl-space-s);
    align-items: center;
  }

  .words {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .small {
    font: var(--cl-type-small);
    color: var(--cl-color-text-muted);
  }

  .approve {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: flex-end;
  }
</style>
