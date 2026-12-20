<!-- PushOptIn: turning this device's notifications on or off, and proving them with a test. Built from ColdLight's Switch, Button and Notice: what cannot be done here is a notice that says why and how, never a switch that cannot work. It draws; the screen reads the browser and the hub and acts (src/api/push.ts, notify_push_*). Its meta is in PushOptIn.variants.ts. -->
<script lang="ts">
  import { BellRing } from "@lucide/svelte";
  import Button from "../../primitives/Button/Button.svelte";
  import Notice from "../../primitives/Notice/Notice.svelte";
  import Switch from "../../primitives/Switch/Switch.svelte";
  import type { PushOptInOutcome, PushOptInState, PushOptInWords } from "./PushOptIn.variants.ts";

  interface Props {
    state: PushOptInState;
    words: PushOptInWords;
    busy?: boolean;
    testing?: boolean;
    outcome?: PushOptInOutcome;
    onchange?: (on: boolean) => void;
    ontest?: () => void;
  }

  let { state, words, busy = false, testing = false, outcome, onchange, ontest }: Props = $props();
</script>

<div class="opt-in" data-state={state.kind}>
  {#if state.kind === "checking"}
    <p class="checking" role="status">{words.checking}</p>
  {:else if state.kind === "cannot"}
    <Notice tone="info" title={words.cannot[state.why].title}>{words.cannot[state.why].body}</Notice>
  {:else if state.kind === "blocked"}
    <Notice tone="warning" title={words.blocked.title}>{words.blocked.body}</Notice>
  {:else}
    <Switch
      label={words.label}
      checked={state.kind === "on"}
      {busy}
      hint={state.kind === "on" ? words.hintOn(state.phones) : words.hintOff(state.phones)}
      {onchange}
    />
    {#if state.kind === "on"}
      <p class="actions">
        <Button icon={BellRing} busy={testing} disabled={busy} onclick={() => ontest?.()}>{words.test}</Button>
      </p>
    {/if}
  {/if}
  {#if outcome?.kind === "tested"}
    {@const said = words.tested(outcome.phones)}
    <Notice tone="success" title={said.title} live>{said.body}</Notice>
  {:else if outcome?.kind === "failed"}
    <Notice tone="danger" title={outcome.title} live>{outcome.message}</Notice>
  {/if}
</div>

<style>
  .opt-in {
    display: grid;
    gap: var(--cl-space-s);
    max-inline-size: var(--cl-size-measure);
  }

  .checking {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .actions {
    margin: 0;
  }
</style>
