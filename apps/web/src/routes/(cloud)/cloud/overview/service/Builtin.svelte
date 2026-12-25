<!-- Builtin: the hub's built-in account as Cloud Admin watches it (ADR 0020, identity_builtin_get): that it exists, its username, its last sign-ins, and the one way its password is reset (a command on the server, never email). -->
<script lang="ts">
  import type { BuiltinAnswer } from "../../../../../api/generated/identity.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import { content } from "../../content.ts";

  interface Props {
    builtin: BuiltinAnswer;
    /** Now, in seconds: how long ago each sign-in was. */
    now: number;
  }

  let { builtin, now }: Props = $props();

  const words = content.builtin;
</script>

<Card title={words.title}>
  {#if !builtin.exists}
    <p class="note">{words.none}</p>
  {:else}
    <p class="note">{words.about(builtin.username)} <code>{builtin.reset}</code></p>
    <p class="label">{words.signIns}</p>
    {#if builtin.sign_ins.length === 0}
      <p class="note">{words.never}</p>
    {:else}
      <ul class="times">
        {#each builtin.sign_ins as at, index (index)}
          <li><Badge tone={index === 0 ? "warning" : "neutral"}>{words.ago(at, now)}</Badge> <time datetime={new Date(at * 1000).toISOString()}>{new Date(at * 1000).toISOString().replace("T", " ").slice(0, 16)} UTC</time></li>
        {/each}
      </ul>
    {/if}
  {/if}
</Card>

<style>
  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    overflow-wrap: anywhere;
  }

  .label {
    margin: var(--cl-space-s) 0 var(--cl-space-2xs);
    font: var(--cl-type-label);
  }

  .times {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }
</style>
